//! `weft targets`: what this build can read and write.

use std::path::Path;
use std::process::ExitCode;

use crate::report;

/// Print every language and target this build can reach, the project's own included.
///
/// A target a project carries itself is as real as one compiled in, so it is listed here: a team
/// asking what they can generate for is asking about their project, not about the binary.
pub fn run(root: &Path) -> ExitCode {
    let mut registry = registry::build();
    let mut declared = Vec::new();
    let mut quiet = diag::Report::new();
    if let Some(project) = config::load(root, &registry::defaults(), &mut quiet) {
        for entry in project.config.extensions.values() {
            let external = extension::External {
                command: entry.command.clone(),
                arguments: entry.arguments.clone(),
                root: project.root.clone(),
            };
            if let Ok(spawned) = external.describe() {
                declared.push(plugin::Emitter::target(&spawned));
                registry.add_emitter(Box::new(spawned));
            }
        }
    }

    report::done("reads");
    for language in registry.languages() {
        let reader = registry.reader(&language);
        let extensions = reader
            .map(|reader| reader.extensions().join(", "))
            .unwrap_or_default();
        report::done(&format!("  {:<14} {extensions}", language.to_string()));
    }

    report::done("writes");
    if registry.targets().is_empty() {
        report::done("  nothing yet; the emitters land next");
    }
    for target in registry.targets() {
        if let Some(emitter) = registry.emitter(&target) {
            let whose = if declared.contains(&target) {
                "  (this project's own)"
            } else {
                ""
            };
            report::done(&format!(
                "  {:<14} .{}  {}{whose}",
                target.to_string(),
                emitter.extension(),
                emitter.describe()
            ));
        }
    }

    report::done("");
    report::done("A target or a language Weft does not carry is a crate that registers one, or a");
    report::done("command this project declares; see docs/extending.md.");
    ExitCode::SUCCESS
}
