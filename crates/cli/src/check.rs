//! `weft check`: read every component, run every pass, and report without writing anything.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use diag::{Color, Report};
use ir::{Component, Target};
use pass::Adapters;
use plugin::Registry;
use tokens::{Layer, TokenSet};

use crate::report;

/// Everything a build needs, read once.
pub struct Project {
    /// The configuration, and the root it was found at.
    pub weft: config::Project,
    /// The resolved tokens.
    pub tokens: TokenSet,
    /// The declared adapters.
    pub adapters: Adapters,
    /// Every component that passed every rule.
    pub components: Vec<Component>,
    /// The readers and emitters this build carries.
    pub registry: Registry,
}

/// Read and check the project rooted at or above `root`.
pub fn load(root: &Path, diagnostics: &mut Report) -> Option<Project> {
    let project = config::load(root, diagnostics)?;
    let registry = registry::build();
    let targets: Vec<Target> = project.config.targets().to_vec();
    // Checking needs no emitter, so a target nothing writes is worth saying once, together.
    let config_path = project.config_path();
    let config_text = std::fs::read_to_string(&config_path).unwrap_or_default();
    let missing = registry.missing_targets(&targets);
    if !missing.is_empty() {
        diagnostics.push(registry.no_emitter_for_all(
            &missing,
            &config_path,
            config::key_span(&config_text, "targets"),
            diag::Severity::Note,
        ));
    }

    let layers: Vec<Layer> = project
        .config
        .design
        .token_layers(&project.root)
        .into_iter()
        .map(|(file, theme, width)| Layer { file, theme, width })
        .collect();
    let (tokens, problems) = TokenSet::load(&layers);
    diagnostics.extend(problems);
    for layer in &layers {
        add_source(diagnostics, &layer.file);
    }

    let adapter_dir = project.path(&project.config.project.adapters);
    let (adapters, problems) = Adapters::load(&adapter_dir, &targets);
    diagnostics.extend(problems);

    // Reading comes first and checking second, because a component may use another one and the
    // check has to know every name the project holds before it can say a name is unknown.
    let mut read = Vec::new();
    for source in sources(&project, &registry) {
        add_source(diagnostics, &source);
        let Ok(text) = std::fs::read_to_string(&source) else {
            continue;
        };
        let relative = source
            .strip_prefix(&project.root)
            .unwrap_or(&source)
            .to_path_buf();
        if let Some(component) = read_one(&registry, &relative, &source, &text, diagnostics) {
            read.push(component);
        }
    }
    // Checking a use of another component needs that component, so every one is kept as it was
    // read: the props and events it declares are what the use is held to.
    let all = read.clone();

    // Two files declaring one component is a question with no answer: whichever is read last
    // would win silently, and the build would write a different one from run to run. A project
    // that authors in several languages says which one it authors in.
    for (at, component) in all.iter().enumerate() {
        let Some(twin) = all[..at].iter().find(|other| other.name == component.name) else {
            continue;
        };
        diagnostics.push(
            diag::Diagnostic::error(diag::Code::DuplicateDeclaration)
                .message(format!(
                    "`{}` is declared in two files: {} and {}",
                    component.name,
                    twin.source.display(),
                    component.source.display()
                ))
                .at(&component.source, diag::Span::ZERO, "declared again here")
                .help(
                    "rename one of them, or name the language this project authors in with                      `language` under `[project]`",
                ),
        );
    }

    diagnostics.extend(pass::cycles(&all));

    let mut components = Vec::new();
    for mut component in read {
        let siblings: Vec<Component> = all
            .iter()
            .filter(|other| other.name != component.name)
            .cloned()
            .collect();
        if pass::run(&mut component, &adapters, &tokens, &siblings, diagnostics) {
            components.push(component);
        }
    }

    Some(Project {
        weft: project,
        tokens,
        adapters,
        components,
        registry,
    })
}

/// Read one source file with the reader its extension names.
fn read_one(
    registry: &Registry,
    relative: &Path,
    source: &Path,
    text: &str,
    diagnostics: &mut Report,
) -> Option<Component> {
    let name = source.file_name()?.to_str()?;
    let Some(reader) = registry.reader_for(name) else {
        // A file Weft recognises as a component but has no reader for, such as a `.ui.swift`
        // before the SwiftUI reader lands.
        diagnostics.push(
            diag::Diagnostic::error(diag::Code::SyntaxError)
                .message("nothing in this build reads this file")
                .at(relative, diag::Span::ZERO, "here")
                .help(format!(
                    "this build reads {}; a reader for another language is a crate that \
                     registers one",
                    registry
                        .languages()
                        .iter()
                        .map(ToString::to_string)
                        .collect::<Vec<_>>()
                        .join(", ")
                )),
        );
        return None;
    };
    reader.read(relative, text, diagnostics)
}

/// Every Weft source file under the configured component directories, in a stable order.
///
/// A file is a component when a registered reader claims its name, or when it sits beside one
/// and carries the `.ui.` marker, so a language with no reader yet is still reported rather than
/// silently skipped.
pub fn sources(project: &config::Project, registry: &Registry) -> Vec<PathBuf> {
    let mut found = Vec::new();
    for directory in &project.config.project.components {
        walk(&project.path(directory), registry, &mut found);
    }
    found.sort();
    // A project that authors in one language reads that language alone, so a directory holding
    // the same component in several of them is not ambiguous.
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

/// Walk a directory, collecting every file whose name a reader recognises.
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

fn add_source(diagnostics: &mut Report, path: &Path) {
    if let Ok(text) = std::fs::read_to_string(path) {
        diagnostics.add_source(diag::SourceFile::new(path, text));
    }
}

/// Run the command.
pub fn run(root: &Path, color: Color) -> ExitCode {
    let mut diagnostics = Report::new();
    let Some(loaded) = load(root, &mut diagnostics) else {
        report::print(&diagnostics, color);
        return ExitCode::FAILURE;
    };

    let failed = report::print(&diagnostics, color);
    if !failed {
        report::done(&format!(
            "{}: {} component{} checked against {} token{} and {} adapter{}",
            loaded.weft.root.display(),
            loaded.components.len(),
            plural(loaded.components.len()),
            loaded.tokens.len(),
            plural(loaded.tokens.len()),
            loaded.adapters.len(),
            plural(loaded.adapters.len())
        ));
        report::done(&format!(
            "read with the {} reader{}",
            loaded
                .registry
                .languages()
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join(", "),
            plural(loaded.registry.languages().len())
        ));
    }
    if failed {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}

fn plural(n: usize) -> &'static str {
    if n == 1 { "" } else { "s" }
}
