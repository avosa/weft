//! `weft check`: read every component, run every pass, and report without writing anything.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use diag::{Color, Report};
use plugin::Registry;

use crate::report;

/// Everything a build needs, read once.
///
/// This is the session's own view, named here because every command already asks for it by this
/// name. The reading, the hashing and the checking live in one place — `session` — so the command
/// line, the language server and the development server cannot drift apart in how they read a
/// project.
pub use session::Session as Project;

/// Read and check the project rooted at or above `root`.
pub fn load(root: &Path, diagnostics: &mut Report) -> Option<Project> {
    session::Session::open(root, diagnostics)
}

/// Every file a reader claims, in a stable order.
pub fn sources(project: &config::Project, registry: &Registry) -> Vec<PathBuf> {
    session::sources(project, registry)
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
