//! `weft targets`: what this build can read and write.

use std::process::ExitCode;

use crate::{registry, report};

/// Print every language and target this binary carries.
pub fn run() -> ExitCode {
    let registry = registry::build();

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
            report::done(&format!(
                "  {:<14} .{}  {}",
                target.to_string(),
                emitter.extension(),
                emitter.describe()
            ));
        }
    }

    report::done("");
    report::done("A target or a language Weft does not carry is a crate that registers one;");
    report::done("see docs/extending.md.");
    ExitCode::SUCCESS
}
