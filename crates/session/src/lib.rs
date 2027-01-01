//! One compiler session.
//!
//! A project is read once and then refreshed by what actually changed. Everything that compiles —
//! the command line, the language server, the development server, the build plugins and the
//! `WebAssembly` build — asks the same session rather than carrying its own copy of the reading,
//! the checking and the bookkeeping.
//!
//! What makes a refresh cheap is a content hash per file and a graph of what leans on what: a
//! component that nothing changed is not read again, and a component whose sibling changed is
//! checked again, because what it is held to is that sibling's own props and events.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use diag::Report;
use ir::Component;
use pass::{Adapters, Capabilities};
use plugin::Registry;
use tokens::{Layer, TokenSet};

/// What one source file was, last time it was read.
#[derive(Clone, Debug)]
struct Read {
    /// A hash of the bytes, so a save that changed nothing costs one hash.
    digest: u64,
    /// The component as the reader gave it, before any pass ran on it.
    raw: Option<Component>,
}

/// A project, held open.
pub struct Session {
    /// The configuration, and the root it was found at.
    pub weft: config::Project,
    /// The readers and emitters this build carries.
    pub registry: Registry,
    /// The resolved tokens.
    pub tokens: TokenSet,
    /// The declared adapters.
    pub adapters: Adapters,
    /// Everything this project's components may ask the application to do.
    pub capabilities: Capabilities,
    /// Every component that passed every rule, in the order their files sort.
    pub components: Vec<Component>,
    /// Everything read, by the file it came from.
    sources: BTreeMap<PathBuf, Read>,
    /// What a refresh found changed, for whoever wants to write only that much.
    changed: BTreeSet<String>,
}

/// What one pass over the project found.
pub struct Pass {
    /// The names whose generated output could differ from last time.
    pub changed: BTreeSet<String>,
    /// Whether anything at all moved.
    pub moved: bool,
}

impl Session {
    /// Open a project: read every source, run every rule, and remember what each file was.
    pub fn open(root: &Path, report: &mut Report) -> Option<Self> {
        let project = config::load(root, &registry::defaults(), report)?;
        let mut registry = registry::build_for(&project.config);
        // A target this project carries itself is a command, registered beside the ones compiled
        // in. From here nothing in the build knows the difference.
        for (name, declared) in &project.config.extensions {
            let external = extension::External {
                command: declared.command.clone(),
                arguments: declared.arguments.clone(),
                root: project.root.clone(),
            };
            match external.describe() {
                Ok(spawned) => registry.add_emitter(Box::new(spawned)),
                Err(diagnostic) => {
                    report.push(diagnostic.help(format!(
                        "`[extensions.{name}]` declares it; remove the entry to build without it"
                    )));
                }
            }
        }
        let mut session = Self {
            weft: project,
            registry,
            tokens: TokenSet::default(),
            adapters: Adapters::default(),
            capabilities: Capabilities::default(),
            components: Vec::new(),
            sources: BTreeMap::new(),
            changed: BTreeSet::new(),
        };
        session.read_tokens(report);
        session.read_adapters(report);
        session.read_capabilities(report);
        session.read_sources(report);
        session.check(report);
        session.changed = session
            .components
            .iter()
            .map(|one| one.name.clone())
            .collect();
        Some(session)
    }

    /// Read again what changed on disk, and check what that change could have reached.
    ///
    /// A file whose bytes are what they were is not read again. Everything that is read again, and
    /// everything that leans on it, is checked again — a component is held to its siblings' props
    /// and events, so a sibling moving is a reason to check it even though its own file did not.
    pub fn refresh(&mut self, report: &mut Report) -> Pass {
        let before: BTreeMap<String, Component> = self
            .components
            .iter()
            .map(|one| (one.name.clone(), one.clone()))
            .collect();
        let tokens_before = self.tokens.clone();

        self.read_tokens(report);
        self.read_adapters(report);
        self.read_capabilities(report);
        let touched = self.read_sources(report);
        self.check(report);

        // A token or an adapter is named by anything, so a change in either reaches every
        // component. A component's own file changing reaches it and whatever uses it.
        let wholesale = self.tokens != tokens_before;
        let mut changed: BTreeSet<String> = BTreeSet::new();
        for component in &self.components {
            let was = before.get(&component.name);
            if wholesale || was != Some(component) || touched.contains(&component.name) {
                changed.insert(component.name.clone());
            }
        }
        // A component that has gone is a change too: whoever writes the output decides what to do
        // about a file whose source is no longer there.
        for name in before.keys() {
            if !self.components.iter().any(|one| &one.name == name) {
                changed.insert(name.clone());
            }
        }
        self.changed.clone_from(&changed);
        Pass {
            moved: !changed.is_empty(),
            changed,
        }
    }

    /// What the last pass found changed.
    pub fn changed(&self) -> &BTreeSet<String> {
        &self.changed
    }

    /// Every file this session is watching, which is every file a change would matter in.
    pub fn watching(&self) -> Vec<PathBuf> {
        let mut out: Vec<PathBuf> = self.sources.keys().cloned().collect();
        for (file, _, _) in self.weft.config.design.token_layers(&self.weft.root) {
            out.push(file);
        }
        out.push(self.weft.path(&self.weft.config.project.adapters));
        out
    }

    fn read_tokens(&mut self, report: &mut Report) {
        let layers: Vec<Layer> = self
            .weft
            .config
            .design
            .token_layers(&self.weft.root)
            .into_iter()
            .map(|(file, theme, width)| Layer { file, theme, width })
            .collect();
        let (tokens, problems) = TokenSet::load(&layers);
        report.extend(problems);
        if let Some(base) = layers.first() {
            report.extend(tokens.require_dark_forms(&base.file));
        }
        for layer in &layers {
            add_source(report, &layer.file);
        }
        self.tokens = tokens;
    }

    fn read_adapters(&mut self, report: &mut Report) {
        let directory = self.weft.path(&self.weft.config.project.adapters);
        let targets: Vec<ir::Target> = self.weft.config.targets().to_vec();
        let (adapters, diagnostics) = Adapters::load(&directory, &targets);
        // A diagnostic needs the file it points into, and these are read before any component is.
        // Said rather than dropped: a file Weft could not read left every component in the project
        // naming an adapter nothing declared, which is a hundred and fifty errors about the wrong
        // thing and not one word about the file.
        if let Ok(entries) = std::fs::read_dir(&directory) {
            for entry in entries.filter_map(Result::ok) {
                add_source(report, &entry.path());
            }
        }
        report.extend(diagnostics);
        self.adapters = adapters;
    }

    /// Read what this project's components may ask the application to do.
    ///
    /// An adapter is a view the platform draws; a capability is something the application does. The
    /// two sit side by side because both are the half Weft never had an opinion about.
    fn read_capabilities(&mut self, report: &mut Report) {
        let directory = self
            .weft
            .path(&self.weft.config.project.adapters)
            .join("capabilities");
        let (capabilities, diagnostics) = Capabilities::load(&directory);
        // A diagnostic needs the file it points into, and these are read before any component is.
        if let Ok(entries) = std::fs::read_dir(&directory) {
            for entry in entries.filter_map(Result::ok) {
                add_source(report, &entry.path());
            }
        }
        report.extend(diagnostics);
        self.capabilities = capabilities;
    }

    /// Read every source whose bytes have changed. Returns the names that were read again.
    fn read_sources(&mut self, report: &mut Report) -> BTreeSet<String> {
        let mut fresh: BTreeMap<PathBuf, Read> = BTreeMap::new();
        let mut touched = BTreeSet::new();
        for source in sources(&self.weft, &self.registry) {
            let Ok(text) = std::fs::read_to_string(&source) else {
                continue;
            };
            add_source(report, &source);
            let digest = digest_of(&text);
            if let Some(was) = self.sources.get(&source)
                && was.digest == digest
            {
                fresh.insert(source, was.clone());
                continue;
            }
            let relative = source
                .strip_prefix(&self.weft.root)
                .unwrap_or(&source)
                .to_path_buf();
            let raw = read_one(&self.registry, &relative, &source, &text, report);
            if let Some(component) = &raw {
                touched.insert(component.name.clone());
            }
            fresh.insert(source, Read { digest, raw });
        }
        self.sources = fresh;
        touched
    }

    /// Run every rule over everything read, which is what decides the components a build writes.
    fn check(&mut self, report: &mut Report) {
        let read: Vec<Component> = self
            .sources
            .values()
            .filter_map(|one| one.raw.clone())
            .collect();
        report.extend(pass::cycles(&read));

        let mut components = Vec::new();
        for mut component in read.clone() {
            let siblings: Vec<Component> = read
                .iter()
                .filter(|other| other.name != component.name)
                .cloned()
                .collect();
            if pass::run(
                &mut component,
                &self.adapters,
                &self.tokens,
                &siblings,
                report,
            ) {
                components.push(component);
            }
        }
        self.components = components;
    }
}

/// A hash of a file's bytes. Not a cryptographic one: this answers "are these the same bytes",
/// which is what a rebuild turns on.
fn digest_of(text: &str) -> u64 {
    use std::hash::{Hash as _, Hasher as _};
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    text.hash(&mut hasher);
    hasher.finish()
}

fn add_source(report: &mut Report, path: &Path) {
    if let Ok(text) = std::fs::read_to_string(path) {
        report.add_source(diag::SourceFile::new(path, text));
    }
}

/// Every file a reader claims, in a stable order.
pub fn sources(project: &config::Project, registry: &Registry) -> Vec<PathBuf> {
    let mut found = Vec::new();
    for directory in &project.config.project.components {
        walk(&project.path(directory), registry, &mut found);
    }
    found.sort();
    let language = &project.config.project.language;
    if !language.is_empty() {
        found.retain(|path| {
            path.file_name()
                .and_then(|name| name.to_str())
                .and_then(|name| registry.reader_for(name))
                .is_some_and(|reader| reader.language().as_str() == language)
        });
    }
    found
}

fn walk(directory: &Path, registry: &Registry, found: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(directory) else {
        return;
    };
    let mut children: Vec<PathBuf> = entries.filter_map(Result::ok).map(|e| e.path()).collect();
    children.sort();
    for child in children {
        if child.is_dir() {
            walk(&child, registry, found);
        } else if child
            .file_name()
            .and_then(|name| name.to_str())
            .is_some_and(|name| registry.reader_for(name).is_some() || name.contains(".ui."))
        {
            found.push(child);
        }
    }
}

/// Read one source with the reader its name claims.
fn read_one(
    registry: &Registry,
    relative: &Path,
    source: &Path,
    text: &str,
    report: &mut Report,
) -> Option<Component> {
    let name = source.file_name()?.to_str()?;
    let reader = registry.reader_for(name)?;
    let mut component = reader.read(relative, text, report)?;
    component.source = relative.to_path_buf();
    Some(component)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A project of this test's own, with one component in it.
    fn project(name: &str) -> PathBuf {
        let root = std::env::temp_dir().join(format!(
            "weft-session-{name}-{}-{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("weft/components")).expect("a project directory");
        std::fs::write(
            root.join("weft.config"),
            "[project]\nname = \"test\"\ntargets = [\"ios\", \"web\"]\n",
        )
        .expect("a configuration");
        std::fs::write(
            root.join("weft/tokens.json"),
            "{\"color\":{\"$type\":\"color\",\"ink\":{\"$value\":\"#101010\"}}}",
        )
        .expect("tokens");
        root
    }

    fn write(root: &Path, name: &str, word: &str) {
        std::fs::write(
            root.join(format!("weft/components/{name}.ui.swift")),
            format!(
                "import SwiftUI\n\nstruct {name}: WeftComponent {{\n  let said: String\n\n  \
                 var body: some View {{\n    VStack {{\n      Text(said)\n        \
                 .foregroundStyle(WeftColor.ink)\n      Text(\"{word}\")\n        \
                 .foregroundStyle(WeftColor.ink)\n    }}\n  }}\n}}\n"
            ),
        )
        .expect("a component");
    }

    /// The point of the whole thing: refreshing after a change says the same as opening fresh.
    /// An incremental build that disagrees with a clean one is worse than no incremental build.
    #[test]
    fn a_refresh_says_what_a_fresh_read_says() {
        let root = project("agrees");
        write(&root, "Card", "one");
        write(&root, "Panel", "two");

        let mut report = Report::new();
        let mut open = Session::open(&root, &mut report).expect("a session");
        assert_eq!(open.components.len(), 2, "{report:?}");

        write(&root, "Card", "three");
        let pass = open.refresh(&mut report);
        assert!(pass.moved);
        assert_eq!(
            pass.changed.iter().cloned().collect::<Vec<_>>(),
            vec!["Card".to_owned()],
            "only the component whose file moved"
        );

        let fresh = Session::open(&root, &mut report).expect("a second session");
        assert_eq!(
            open.components, fresh.components,
            "a refresh is a clean read"
        );
    }

    /// A save that changed nothing is not a reason to write anything.
    #[test]
    fn a_save_that_changed_nothing_moves_nothing() {
        let root = project("quiet");
        write(&root, "Card", "one");

        let mut report = Report::new();
        let mut open = Session::open(&root, &mut report).expect("a session");
        write(&root, "Card", "one");

        let pass = open.refresh(&mut report);
        assert!(!pass.moved, "the bytes are what they were");
    }

    /// A token is named by anything, so a change in one reaches everything.
    #[test]
    fn a_token_change_reaches_every_component() {
        let root = project("tokens");
        write(&root, "Card", "one");
        write(&root, "Panel", "two");

        let mut report = Report::new();
        let mut open = Session::open(&root, &mut report).expect("a session");
        std::fs::write(
            root.join("weft/tokens.json"),
            "{\"color\":{\"$type\":\"color\",\"ink\":{\"$value\":\"#202020\"}}}",
        )
        .expect("tokens again");

        let pass = open.refresh(&mut report);
        assert_eq!(pass.changed.len(), 2, "a colour every component names");
    }
}
