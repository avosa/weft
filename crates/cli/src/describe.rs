//! `weft project describe`: the one machine-readable description of a build.
//!
//! Every build integration used to work the project out for itself — the Vite plugin walked for
//! `weft.config` and parsed it, the Gradle task hardcoded which files to watch, the `SwiftPM`
//! plugin assumed an extension. Each of those is a copy of the compiler's own knowledge, kept in
//! step by hand, and each drifts the first time the compiler learns something new.
//!
//! So the compiler says it once. This is the only description: what it reads, what it writes,
//! where each of those lives, who owns each generated file, which toolchain it generated against,
//! and which readers and emitters this build carries. A plugin that reads this needs to know
//! nothing else, and a plugin that knows anything else is a plugin that will be wrong.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use diag::{Color, Report};
use ir::Target;
use serde::Serialize;

use crate::{check, ownership, report};

/// Everything a build tool needs to know about one project.
#[derive(Debug, Serialize)]
pub struct Description {
    /// The Weft release that wrote this description.
    pub weft: String,
    /// The IR version its generated files carry.
    pub ir: u32,
    /// The project root, absolute, so a tool can resolve every relative path below it.
    pub root: PathBuf,
    /// What the project is called and the one language it authors in, where it names one.
    pub project: ProjectFacts,
    /// Everything a build reads. A change in any of these is a reason to compile again.
    pub inputs: Inputs,
    /// Every component that passed every rule, and what it leans on.
    pub components: Vec<ComponentFacts>,
    /// Every target this project generates for.
    pub targets: Vec<TargetFacts>,
    /// Who owns the generated files.
    pub ownership: OwnershipFacts,
    /// What this build of the compiler can read and write, which is not the same as what the
    /// project asks for: a project naming a target this build cannot write is a diagnostic.
    pub plugins: Plugins,
}

/// What the project is called, and how it is authored.
#[derive(Debug, Serialize)]
pub struct ProjectFacts {
    /// The name, which generated headers carry.
    pub name: String,
    /// The one authoring language, or empty where the project authors in several.
    pub language: String,
}

/// Every file a build reads, relative to the root.
#[derive(Debug, Serialize)]
pub struct Inputs {
    /// The configuration file.
    pub config: PathBuf,
    /// The toolchain lock, where the project has one.
    pub lock: Option<PathBuf>,
    /// The directories components are read from.
    pub components: Vec<PathBuf>,
    /// The adapter directory.
    pub adapters: PathBuf,
    /// Every token layer, in the order they resolve.
    pub tokens: Vec<TokenLayer>,
    /// Every component source, which is what a watcher watches.
    pub sources: Vec<SourceFile>,
}

/// One layer of design tokens.
#[derive(Debug, Serialize)]
pub struct TokenLayer {
    /// The file, relative to the root.
    pub path: PathBuf,
    /// The appearance it applies to.
    pub theme: String,
    /// The width class it applies to, where it applies to one.
    pub width: Option<String>,
}

/// One component source.
#[derive(Debug, Serialize)]
pub struct SourceFile {
    /// The file, relative to the root.
    pub path: PathBuf,
    /// The language it is written in.
    pub language: String,
}

/// One component, and what it leans on.
#[derive(Debug, Serialize)]
pub struct ComponentFacts {
    /// Its name, which is the name every target writes it under.
    pub name: String,
    /// Its one source file, relative to the root.
    pub source: PathBuf,
    /// The language that source is written in.
    pub language: String,
    /// The other shared components it draws, by name.
    pub uses: Vec<String>,
    /// The adapters it draws, which each target supplies natively.
    pub adapters: Vec<String>,
    /// The slots it draws by name, where it names them.
    pub slots: Vec<String>,
}

/// One target: where it writes, what it writes there, and what it generated against.
#[derive(Debug, Serialize)]
pub struct TargetFacts {
    /// The target identifier, such as `ios`.
    pub id: String,
    /// What the emitter says it writes, in its own words.
    pub writes: String,
    /// The extension its files carry, without the dot.
    pub extension: String,
    /// Where it writes, relative to the root.
    pub out: PathBuf,
    /// Every file it writes there, with who owns each.
    pub outputs: Vec<OutputFile>,
}

/// One generated file.
#[derive(Debug, Serialize)]
pub struct OutputFile {
    /// The file, relative to the root.
    pub path: PathBuf,
    /// The component it came from, or absent where it is a target's own support file.
    pub component: Option<String>,
    /// `managed` where Weft writes it, `detached` where the developer has taken it.
    pub ownership: &'static str,
}

/// Who owns what.
#[derive(Debug, Serialize)]
pub struct OwnershipFacts {
    /// The manifest, relative to the root, whether or not it exists yet.
    pub manifest: PathBuf,
    /// How many generated files Weft writes.
    pub managed: usize,
    /// How many the developer has taken.
    pub detached: usize,
}

/// What this build of the compiler carries.
#[derive(Debug, Serialize)]
pub struct Plugins {
    /// The languages it can read.
    pub reads: Vec<String>,
    /// The targets it can write.
    pub writes: Vec<String>,
}

/// Write the description, as JSON or as lines a person reads.
pub fn run(root: &Path, color: Color, json: bool) -> ExitCode {
    let mut diagnostics = Report::new();
    let Some(loaded) = check::load(root, &mut diagnostics) else {
        report::print(&diagnostics, color);
        return ExitCode::FAILURE;
    };
    // A project that does not compile still has a description: a build tool asks what to watch
    // before it asks whether the sources are good, and an editor asks both at once.
    report::print(&diagnostics, color);

    let description = describe(&loaded);
    if json {
        match serde_json::to_string_pretty(&description) {
            Ok(text) => println!("{text}"),
            Err(error) => {
                report::fail(
                    &format!("the description could not be written: {error}"),
                    "this is a bug; please report it",
                );
                return ExitCode::FAILURE;
            }
        }
    } else {
        print_lines(&description);
    }
    ExitCode::SUCCESS
}

/// Everything the description says about one loaded project.
fn describe(loaded: &check::Project) -> Description {
    let root = &loaded.weft.root;
    let ownership = ownership::Ownership::load(root);
    let registry = &loaded.registry;

    let lock = root.join("weft.lock");
    let inputs = Inputs {
        config: ownership::relative(root, &loaded.weft.config_path()),
        lock: lock.exists().then(|| PathBuf::from("weft.lock")),
        components: loaded.weft.config.project.components.clone(),
        adapters: loaded.weft.config.project.adapters.clone(),
        tokens: loaded
            .weft
            .config
            .design
            .token_layers(root)
            .into_iter()
            .map(|(file, theme, width)| TokenLayer {
                path: ownership::relative(root, &file),
                theme: theme.to_string(),
                width: width.map(|width| width.to_string()),
            })
            .collect(),
        sources: session::sources(&loaded.weft, registry)
            .into_iter()
            .map(|path| SourceFile {
                language: path
                    .file_name()
                    .and_then(|name| name.to_str())
                    .and_then(|name| registry.reader_for(name))
                    .map(|reader| reader.language().to_string())
                    .unwrap_or_default(),
                path: ownership::relative(root, &path),
            })
            .collect(),
    };

    let components: Vec<ComponentFacts> = loaded
        .components
        .iter()
        .map(|component| ComponentFacts {
            name: component.name.clone(),
            source: component.source.clone(),
            language: component.language.to_string(),
            uses: drawn(component, |name| {
                loaded.components.iter().any(|one| one.name == *name)
            }),
            adapters: drawn(component, |name| {
                !loaded.components.iter().any(|one| one.name == *name)
            }),
            slots: component.slot_names(),
        })
        .collect();

    let targets: Vec<TargetFacts> = loaded
        .weft
        .config
        .targets()
        .iter()
        .filter_map(|target| target_facts(loaded, target, &ownership))
        .collect();
    let detached = ownership.count();
    let managed = targets
        .iter()
        .flat_map(|target| &target.outputs)
        .filter(|file| file.ownership == "managed")
        .count();

    Description {
        weft: crate::WEFT_VERSION.to_owned(),
        ir: ir::IR_VERSION,
        root: root.clone(),
        project: ProjectFacts {
            name: loaded.weft.config.project.name.clone(),
            language: loaded.weft.config.project.language.clone(),
        },
        inputs,
        components,
        targets,
        ownership: OwnershipFacts {
            manifest: PathBuf::from(ownership::MANIFEST),
            managed,
            detached,
        },
        plugins: Plugins {
            reads: registry
                .languages()
                .iter()
                .map(ToString::to_string)
                .collect(),
            writes: registry.targets().iter().map(ToString::to_string).collect(),
        },
    }
}

/// What one target writes, asked of the emitter rather than guessed from the target's name.
fn target_facts(
    loaded: &check::Project,
    target: &Target,
    ownership: &ownership::Ownership,
) -> Option<TargetFacts> {
    let emitter = loaded.registry.emitter(target)?;
    let out = loaded.weft.config.output_dir(target);
    let directory = loaded.weft.path(&out);

    let support = plugin::SupportContext {
        config: &loaded.weft.config,
        tokens: &loaded.tokens,
        adapters: &loaded.adapters,
        capabilities: &loaded.capabilities,
        components: &loaded.components,
        weft_version: crate::WEFT_VERSION,
    };
    let mut outputs: Vec<OutputFile> = emitter
        .emit_support(&support)
        .unwrap_or_default()
        .iter()
        .map(|file| output_file(ownership, &loaded.weft.root, &directory, &file.path, None))
        .collect();

    let siblings = loaded.components.as_slice();
    for component in &loaded.components {
        let context = plugin::Context {
            component,
            config: &loaded.weft.config,
            tokens: &loaded.tokens,
            adapters: &loaded.adapters,
            siblings,
            weft_version: crate::WEFT_VERSION,
        };
        for file in emitter.emit(&context).unwrap_or_default() {
            outputs.push(output_file(
                ownership,
                &loaded.weft.root,
                &directory,
                &file.path,
                Some(component.name.clone()),
            ));
        }
    }

    Some(TargetFacts {
        id: target.to_string(),
        writes: emitter.describe(),
        extension: emitter.extension().to_owned(),
        out,
        outputs,
    })
}

/// One generated file, with who owns it read from the manifest rather than from its header.
fn output_file(
    ownership: &ownership::Ownership,
    root: &Path,
    directory: &Path,
    name: &Path,
    component: Option<String>,
) -> OutputFile {
    let path = ownership::relative(root, &directory.join(name));
    OutputFile {
        ownership: if ownership.is_detached(&path) {
            "detached"
        } else {
            "managed"
        },
        path,
        component,
    }
}

/// The names a component draws that are not primitives, kept by whether they are shared
/// components or adapters.
fn drawn(component: &ir::Component, keep: impl Fn(&String) -> bool) -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    component.body.visit(&mut |node| {
        if let ir::Node::Element { element } = node
            && element.kind.primitive().is_none()
        {
            let name = element.kind.name().to_owned();
            if keep(&name) && !names.contains(&name) {
                names.push(name);
            }
        }
    });
    names.sort();
    names
}

/// The same description, for a person at a terminal.
fn print_lines(description: &Description) {
    report::done(&format!(
        "{} {} in {}",
        description.project.name,
        description.weft,
        description.root.display()
    ));
    report::done(&format!(
        "  reads   {} components, {} token layers",
        description.components.len(),
        description.inputs.tokens.len()
    ));
    for target in &description.targets {
        report::done(&format!(
            "  writes  {:<10} {} files into {}",
            target.id,
            target.outputs.len(),
            target.out.display()
        ));
    }
    report::done(&format!(
        "  owns    {} managed, {} detached",
        description.ownership.managed, description.ownership.detached
    ));
    report::done("");
    report::done("Run with `--json` for the whole description, which is what a build tool reads.");
}
