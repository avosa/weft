//! `weft build`: read every component, run every rule, and write the generated source.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use weft_diag::{Color, Report};
use weft_ir::Document;
use weft_plugin::{Context, Generated, SupportContext};

use crate::{check, report};

/// What a build wrote, so it can be reported and tested.
#[derive(Debug, Default)]
pub struct Written {
    /// Files written for the first time.
    pub created: Vec<PathBuf>,
    /// Files whose contents changed.
    pub changed: Vec<PathBuf>,
    /// Files that were already exactly right.
    pub unchanged: Vec<PathBuf>,
}

impl Written {
    /// Whether anything would be written or rewritten.
    pub fn is_stale(&self) -> bool {
        !self.created.is_empty() || !self.changed.is_empty()
    }

    /// Every file that is not already current, in a stable order.
    pub fn stale(&self) -> Vec<&PathBuf> {
        self.created.iter().chain(&self.changed).collect()
    }

    /// A one-line summary.
    pub fn summary(&self) -> String {
        format!(
            "{} written, {} changed, {} already current",
            self.created.len(),
            self.changed.len(),
            self.unchanged.len()
        )
    }
}

/// Generate every target's source for the project rooted at or above `root`.
pub fn run(root: &Path, color: Color, write_ir: bool, dry_run: bool, check: bool) -> ExitCode {
    let dry_run = dry_run || check;
    let mut diagnostics = Report::new();
    let Some(loaded) = check::load(root, &mut diagnostics) else {
        report::print(&diagnostics, color);
        return ExitCode::FAILURE;
    };

    // A build cannot proceed on a target nothing writes, where a check could.
    let targets = loaded.weft.config.targets().to_vec();
    let missing = loaded.registry.missing_targets(&targets);
    if !missing.is_empty() {
        let config_path = loaded.weft.config_path();
        let text = std::fs::read_to_string(&config_path).unwrap_or_default();
        diagnostics.push(loaded.registry.no_emitter_for_all(
            &missing,
            &config_path,
            weft_config::key_span(&text, "targets"),
            weft_diag::Severity::Error,
        ));
    }

    if report::print(&diagnostics, color) {
        return ExitCode::FAILURE;
    }

    let mut written = Written::default();
    let mut failures = Report::new();

    for target in &targets {
        let Some(emitter) = loaded.registry.emitter(target) else {
            continue;
        };
        let directory = loaded.weft.path(loaded.weft.config.output_dir(target));

        let support = SupportContext {
            config: &loaded.weft.config,
            tokens: &loaded.tokens,
            adapters: &loaded.adapters,
            components: &loaded.components,
            weft_version: crate::WEFT_VERSION,
        };
        match emitter.emit_support(&support) {
            Ok(files) => place(&directory, &files, dry_run, &mut written, &mut failures),
            Err(problems) => failures.extend(problems),
        }

        for component in &loaded.components {
            let context = Context {
                component,
                config: &loaded.weft.config,
                tokens: &loaded.tokens,
                adapters: &loaded.adapters,
                weft_version: crate::WEFT_VERSION,
            };
            match emitter.emit(&context) {
                Ok(files) => place(&directory, &files, dry_run, &mut written, &mut failures),
                Err(problems) => failures.extend(problems),
            }
        }
    }

    if write_ir {
        let directory = loaded.weft.path("weft/ir");
        let files: Vec<Generated> = loaded
            .components
            .iter()
            .map(|component| {
                Generated::new(
                    format!("{}.ir.json", component.name),
                    Document::new(crate::WEFT_VERSION, component.clone()).to_json(),
                )
            })
            .collect();
        place(&directory, &files, dry_run, &mut written, &mut failures);
    }

    if report::print(&failures, color) {
        return ExitCode::FAILURE;
    }

    if check && written.is_stale() {
        for path in written.stale() {
            report::fail(
                &format!("{} is not what this Weft would write", path.display()),
                "run `weft build` and review the diff",
            );
        }
        return ExitCode::FAILURE;
    }

    report::done(&format!(
        "{} for {}: {}",
        if dry_run { "would write" } else { "wrote" },
        targets
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join(", "),
        written.summary()
    ));
    ExitCode::SUCCESS
}

/// Write each file, leaving one that is already exactly right untouched.
///
/// Not rewriting an unchanged file keeps a build from churning timestamps, which is what makes
/// an incremental Xcode or Gradle build skip work it does not need to do.
fn place(
    directory: &Path,
    files: &[Generated],
    dry_run: bool,
    written: &mut Written,
    failures: &mut Report,
) {
    for file in files {
        let path = directory.join(&file.path);
        let existing = std::fs::read_to_string(&path).ok();
        match existing {
            Some(text) if text == file.text => {
                written.unchanged.push(path);
                continue;
            }
            Some(_) => written.changed.push(path.clone()),
            None => written.created.push(path.clone()),
        }
        if dry_run {
            continue;
        }
        if let Some(parent) = path.parent()
            && let Err(error) = std::fs::create_dir_all(parent)
        {
            failures.push(
                weft_diag::Diagnostic::error(weft_diag::Code::ConfigInvalid).message(format!(
                    "{} could not be created: {error}",
                    parent.display()
                )),
            );
            continue;
        }
        if let Err(error) = std::fs::write(&path, &file.text) {
            failures.push(
                weft_diag::Diagnostic::error(weft_diag::Code::ConfigInvalid)
                    .message(format!("{} could not be written: {error}", path.display())),
            );
        }
    }
}
