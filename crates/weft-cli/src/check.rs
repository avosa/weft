//! `weft check`: read every component, run every pass, and report without writing anything.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use weft_diag::{Color, Report};
use weft_ir::{Component, Language};
use weft_pass::Adapters;
use weft_tokens::{Layer, TokenSet};

use crate::report;

/// Everything a build needs, read once.
pub struct Project {
    /// The configuration, and the root it was found at.
    pub weft: weft_config::Project,
    /// The resolved tokens.
    pub tokens: TokenSet,
    /// The declared adapters.
    pub adapters: Adapters,
    /// Every component that passed every rule.
    pub components: Vec<Component>,
}

/// Read and check the project rooted at or above `root`.
pub fn load(root: &Path, diagnostics: &mut Report) -> Option<Project> {
    let project = weft_config::load(root, diagnostics)?;
    let platforms: Vec<weft_config::Platform> = project.config.platforms().collect();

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
    let (adapters, problems) = Adapters::load(&adapter_dir, &platforms);
    diagnostics.extend(problems);

    let mut components = Vec::new();
    for source in sources(&project) {
        add_source(diagnostics, &source);
        let Ok(text) = std::fs::read_to_string(&source) else {
            continue;
        };
        let relative = source
            .strip_prefix(&project.root)
            .unwrap_or(&source)
            .to_path_buf();
        let Some(mut component) = read_one(&relative, &source, &text, diagnostics) else {
            continue;
        };
        if weft_pass::run(&mut component, &adapters, &tokens, diagnostics) {
            components.push(component);
        }
    }

    Some(Project {
        weft: project,
        tokens,
        adapters,
        components,
    })
}

/// Read one source file with the reader its extension names.
fn read_one(
    relative: &Path,
    source: &Path,
    text: &str,
    diagnostics: &mut Report,
) -> Option<Component> {
    let name = source.file_name()?.to_str()?;
    match Language::of_file(name) {
        Some(Language::Vue) => weft_read_vue::read(relative, text, diagnostics),
        // The SwiftUI and Compose readers land together, so a file in either language is
        // reported rather than half-read.
        Some(language) => {
            diagnostics.push(
                weft_diag::Diagnostic::error(weft_diag::Code::SyntaxError)
                    .message(format!("this Weft release has no {language} reader yet"))
                    .at(relative, weft_diag::Span::ZERO, "here")
                    .help("write the component in Vue, or wait for the reader this release names"),
            );
            None
        }
        None => None,
    }
}

/// Every Weft source file under the configured component directories, in a stable order.
pub fn sources(project: &weft_config::Project) -> Vec<PathBuf> {
    let mut found = Vec::new();
    for directory in &project.config.project.components {
        walk(&project.path(directory), &mut found);
    }
    found.sort();
    found
}

/// Walk a directory, collecting every file whose name a reader recognises.
fn walk(directory: &Path, found: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(directory) else {
        return;
    };
    let mut children: Vec<PathBuf> = entries.filter_map(Result::ok).map(|e| e.path()).collect();
    children.sort();
    for child in children {
        if child.is_dir() {
            walk(&child, found);
        } else if child
            .file_name()
            .and_then(|name| name.to_str())
            .is_some_and(|name| Language::of_file(name).is_some())
        {
            found.push(child);
        }
    }
}

fn add_source(diagnostics: &mut Report, path: &Path) {
    if let Ok(text) = std::fs::read_to_string(path) {
        diagnostics.add_source(weft_diag::SourceFile::new(path, text));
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
