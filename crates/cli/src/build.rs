//! `weft build`: read every component, run every rule, and write the generated source.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use diag::{Color, Report};
use ir::{Document, Target};
use plugin::{Context, Generated, SupportContext};

use crate::{check, report};

/// The project's root and who owns what inside it, which every write is checked against.
pub struct Owned<'a> {
    /// The project root, so a path can be read as the manifest lists it.
    pub root: &'a Path,
    /// Which files the developer owns.
    pub ownership: &'a crate::ownership::Ownership,
}

/// What a build was asked to do, beyond reading the configuration.
#[derive(Debug, Default, Clone)]
pub struct Options {
    /// Also write the intermediate representation, which another tool can read.
    pub write_ir: bool,
    /// Report what would be written without writing it.
    pub dry_run: bool,
    /// Fail when anything on disk is not what this Weft would write.
    pub check: bool,
    /// Generate only these targets, rather than every target the project lists.
    pub only: Vec<String>,
    /// Write into this directory rather than where the configuration says.
    ///
    /// A build tool that sandboxes its writes, as `SwiftPM` does, hands a directory it owns.
    pub out: Option<PathBuf>,
}

impl Options {
    /// Whether anything will actually be written.
    pub fn writes(&self) -> bool {
        !self.dry_run && !self.check
    }
}

/// What a build wrote, so it can be reported and tested.
#[derive(Debug, Default)]
pub struct Written {
    /// Files written for the first time.
    pub created: Vec<PathBuf>,
    /// Files whose contents changed.
    pub changed: Vec<PathBuf>,
    /// Files that were already exactly right.
    pub unchanged: Vec<PathBuf>,
    /// Files the developer owns, which a build never writes.
    pub detached: Vec<PathBuf>,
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
        let mine = if self.detached.is_empty() {
            String::new()
        } else {
            format!(", {} yours", self.detached.len())
        };
        format!(
            "{} written, {} changed, {} already current{mine}",
            self.created.len(),
            self.changed.len(),
            self.unchanged.len()
        )
    }
}

/// Generate every target's source for the project rooted at or above `root`.
pub fn run(root: &Path, color: Color, options: &Options) -> ExitCode {
    let mut diagnostics = Report::new();
    let Some(loaded) = check::load(root, &mut diagnostics) else {
        report::print(&diagnostics, color);
        return ExitCode::FAILURE;
    };

    let targets = match narrow(&loaded, &options.only) {
        Ok(targets) => targets,
        Err(message) => {
            report::fail(&message, "name a target the project lists, such as `ios`");
            return ExitCode::FAILURE;
        }
    };
    if options.out.is_some() && targets.len() != 1 {
        report::fail(
            "`--out` writes one target into one directory",
            "narrow the build with `--target`, or leave `--out` off",
        );
        return ExitCode::FAILURE;
    }

    // A build cannot proceed on a target nothing writes, where a check could.
    let missing = loaded.registry.missing_targets(&targets);
    if !missing.is_empty() {
        let config_path = loaded.weft.config_path();
        let text = std::fs::read_to_string(&config_path).unwrap_or_default();
        diagnostics.push(loaded.registry.no_emitter_for_all(
            &missing,
            &config_path,
            config::key_span(&text, "targets"),
            diag::Severity::Error,
        ));
    }
    if report::print(&diagnostics, color) {
        return ExitCode::FAILURE;
    }

    let (written, failures) = generate(&loaded, &targets, options);
    if report::print(&failures, color) {
        return ExitCode::FAILURE;
    }

    if options.check && written.is_stale() {
        for path in written.stale() {
            report::fail(
                &format!("{} is not what this Weft would write", path.display()),
                "run `weft build` and review the diff",
            );
        }
        return ExitCode::FAILURE;
    }

    let named: Vec<String> = targets.iter().map(ToString::to_string).collect();
    report::done(&format!(
        "{} for {}: {}",
        if options.writes() {
            "wrote"
        } else {
            "would write"
        },
        named.join(", "),
        written.summary()
    ));
    ExitCode::SUCCESS
}

/// Write every target's files, and the IR document where it was asked for.
fn generate(loaded: &check::Project, targets: &[Target], options: &Options) -> (Written, Report) {
    let ownership = crate::ownership::Ownership::load(&loaded.weft.root);
    let owned = Owned {
        root: &loaded.weft.root,
        ownership: &ownership,
    };
    let mut written = Written::default();
    let mut failures = Report::new();

    for target in targets {
        let Some(emitter) = loaded.registry.emitter(target) else {
            continue;
        };
        let directory = output_for(loaded, target, options);

        let support = SupportContext {
            config: &loaded.weft.config,
            tokens: &loaded.tokens,
            adapters: &loaded.adapters,
            components: &loaded.components,
            weft_version: crate::WEFT_VERSION,
        };
        match emitter.emit_support(&support) {
            Ok(files) => place(
                &directory,
                &files,
                options,
                &owned,
                &mut written,
                &mut failures,
            ),
            Err(problems) => failures.extend(problems),
        }

        for component in &loaded.components {
            let siblings: Vec<ir::Component> = loaded
                .components
                .iter()
                .filter(|other| other.name != component.name)
                .cloned()
                .collect();
            let context = Context {
                component,
                config: &loaded.weft.config,
                tokens: &loaded.tokens,
                adapters: &loaded.adapters,
                siblings: &siblings,
                weft_version: crate::WEFT_VERSION,
            };
            match emitter.emit(&context) {
                Ok(files) => place(
                    &directory,
                    &files,
                    options,
                    &owned,
                    &mut written,
                    &mut failures,
                ),
                Err(problems) => failures.extend(problems),
            }
        }
    }

    if options.write_ir {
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
        place(
            &directory,
            &files,
            options,
            &owned,
            &mut written,
            &mut failures,
        );
    }

    (written, failures)
}

/// Where one target writes, which `--out` overrides.
fn output_for(loaded: &check::Project, target: &Target, options: &Options) -> PathBuf {
    match &options.out {
        Some(out) if out.is_absolute() => out.clone(),
        Some(out) => loaded.weft.path(out),
        None => loaded.weft.path(loaded.weft.config.output_dir(target)),
    }
}

/// The targets to generate, narrowed by `--target` where it was given.
fn narrow(loaded: &check::Project, only: &[String]) -> Result<Vec<Target>, String> {
    let listed = loaded.weft.config.targets();
    if only.is_empty() {
        return Ok(listed.to_vec());
    }
    let mut out = Vec::new();
    for name in only {
        let target: Target = name
            .parse()
            .map_err(|error: ir::BadIdentifier| error.to_string())?;
        if !listed.contains(&target) {
            let names: Vec<String> = listed.iter().map(ToString::to_string).collect();
            return Err(format!(
                "this project does not list `{target}`; it lists {}",
                names.join(", ")
            ));
        }
        out.push(target);
    }
    Ok(out)
}

/// Write each file, leaving one that is already exactly right untouched.
///
/// Not rewriting an unchanged file keeps a build from churning timestamps, which is what makes an
/// incremental Xcode or Gradle build skip work it does not need to do.
fn place(
    directory: &Path,
    files: &[Generated],
    options: &Options,
    owned: &Owned<'_>,
    written: &mut Written,
    failures: &mut Report,
) {
    for file in files {
        let path = directory.join(&file.path);
        // A file the developer owns is left exactly as they left it, whatever this build would
        // have written there. Ejecting is permanent, and a build is where that has to hold.
        if owned
            .ownership
            .is_detached(&crate::ownership::relative(owned.root, &path))
        {
            written.detached.push(path);
            continue;
        }
        match std::fs::read_to_string(&path).ok() {
            Some(text) if text == file.text => {
                written.unchanged.push(path);
                continue;
            }
            Some(_) => written.changed.push(path.clone()),
            None => written.created.push(path.clone()),
        }
        if !options.writes() {
            continue;
        }
        if let Some(parent) = path.parent()
            && let Err(error) = std::fs::create_dir_all(parent)
        {
            failures.push(
                diag::Diagnostic::error(diag::Code::ConfigInvalid).message(format!(
                    "{} could not be created: {error}",
                    parent.display()
                )),
            );
            continue;
        }
        if let Err(error) = std::fs::write(&path, &file.text) {
            failures.push(
                diag::Diagnostic::error(diag::Code::ConfigInvalid)
                    .message(format!("{} could not be written: {error}", path.display())),
            );
        }
    }
}
