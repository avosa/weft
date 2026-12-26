//! `weft pack`: a project's generated output as each ecosystem's own package.
//!
//! A team should be able to take a feature without taking Weft. A package holds the generated
//! source and the manifest its ecosystem expects — a `Package.swift`, a `build.gradle.kts`, a
//! `package.json` — so a consumer installs it and uses it through ordinary native APIs with no
//! Weft installed, and nothing of Weft running inside it.
//!
//! Beside each package goes the source distribution: the Weft sources the package was generated
//! from, so another project can `weft add` it and generate for a target this one never named.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use diag::{Color, Report};
use ir::Target;
use plugin::PackageContext;

use crate::report;

/// Where the generated source sits inside a package, per target.
///
/// A Swift package compiles everything under one directory, a Gradle module expects Kotlin under
/// its own tree, and an npm package publishes whatever its manifest lists.
fn sources_under(target: &Target) -> &'static str {
    match target.as_str() {
        "ios" => "Sources/Weft",
        "android" => "src/main/kotlin/weft/generated",
        // Anything else publishes whatever its manifest lists, and `src` is the convention.
        _ => "src",
    }
}

/// Write one package per target, or one named target.
pub fn run(root: &Path, color: Color, out: Option<PathBuf>, only: Option<&str>) -> ExitCode {
    let mut diagnostics = Report::new();
    let Some(session) = session::Session::open(root, &mut diagnostics) else {
        report::print(&diagnostics, color);
        return ExitCode::FAILURE;
    };
    if report::print(&diagnostics, color) {
        return ExitCode::FAILURE;
    }

    let wanted: Vec<Target> = match &only {
        Some(name) => match name.parse::<Target>() {
            Ok(target) => vec![target],
            Err(error) => {
                report::fail(&error.to_string(), "name a target, such as `ios`");
                return ExitCode::FAILURE;
            }
        },
        None => session.weft.config.project.targets.clone(),
    };

    let into = out.unwrap_or_else(|| PathBuf::from("packages"));
    let into = if into.is_absolute() {
        into
    } else {
        session.weft.root.join(into)
    };
    let version = session
        .weft
        .lock
        .as_ref()
        .map_or_else(|| "0.1.0".to_owned(), |lock| lock.weft.clone());

    let mut written = 0usize;
    for target in &wanted {
        match one(root, &session, target, &into, &version, color) {
            ExitCode::SUCCESS => written += 1,
            failure => return failure,
        }
    }

    report::done(&format!(
        "packed {written} for {}",
        into.strip_prefix(&session.weft.root)
            .unwrap_or(&into)
            .display()
    ));
    report::done("A consumer installs one of these and uses it with no Weft installed.");
    ExitCode::SUCCESS
}

/// One target's package: its manifest, its generated source, and the sources it came from.
fn one(
    root: &Path,
    session: &session::Session,
    target: &Target,
    into: &Path,
    version: &str,
    color: Color,
) -> ExitCode {
    {
        let Some(emitter) = session.registry.emitter(target) else {
            report::fail(
                &format!("nothing in this build writes `{target}`"),
                "run `weft targets` to see what it does",
            );
            return ExitCode::FAILURE;
        };
        let directory = into.join(target.as_str());
        let sources = sources_under(target);
        let context = PackageContext {
            name: &session.weft.config.project.name,
            version,
            config: &session.weft.config,
            components: &session.components,
            sources,
            weft_version: crate::WEFT_VERSION,
        };
        let manifest = match emitter.packaged(&context) {
            Ok(files) => files,
            Err(problems) => {
                let mut report = Report::new();
                report.extend(problems);
                report::print(&report, color);
                return ExitCode::FAILURE;
            }
        };

        // The generated source, written where this ecosystem expects it rather than where the
        // project places it in its own tree. This is the ordinary build, pointed elsewhere: a
        // package holds what a build holds, so nothing about writing it is different here.
        let options = build::Options {
            only: vec![target.as_str().to_owned()],
            out: Some(directory.join(sources)),
            ..build::Options::default()
        };
        if build::run(root, Color::Never, &options) != ExitCode::SUCCESS {
            report::fail(
                &format!("the build for `{target}` did not finish"),
                "run `weft build` and read what it says",
            );
            return ExitCode::FAILURE;
        }
        for file in &manifest {
            let path = directory.join(&file.path);
            if let Some(parent) = path.parent()
                && let Err(error) = std::fs::create_dir_all(parent)
            {
                report::fail(&error.to_string(), "check the directory is writable");
                return ExitCode::FAILURE;
            }
            if let Err(error) = std::fs::write(&path, &file.text) {
                report::fail(&error.to_string(), "check the directory is writable");
                return ExitCode::FAILURE;
            }
        }

        // What the host supplies: every adapter this project declares, and the hooks the
        // generated support expects. A package is usable with no Weft, not with nothing at all,
        // and what it needs from the application around it is written down rather than found out
        // at the first build.
        let expected = expects(session, target);
        if let Err(error) = std::fs::write(directory.join("README.md"), expected) {
            report::fail(&error.to_string(), "check the directory is writable");
            return ExitCode::FAILURE;
        }

        // The source distribution, so another project can take the components rather than the
        // output: this is what `weft add` reads.
        let distributed = match distribute(session, &directory.join("weft")) {
            Ok(count) => count,
            Err(message) => {
                report::fail(&message, "check the directory is writable");
                return ExitCode::FAILURE;
            }
        };

        report::done(&format!(
            "  {:<10} {} manifest, {distributed} source",
            target.to_string(),
            manifest.len()
        ));
    }
    ExitCode::SUCCESS
}

/// What a consumer has to supply, which is every adapter and every hook the output names.
fn expects(session: &session::Session, target: &Target) -> String {
    let mut out = format!(
        "# {} for {target}\n\n\
         Generated by Weft {}. Ordinary {target} source: nothing from Weft runs inside it, and \
         nothing has to be installed to build it.\n\n",
        session.weft.config.project.name,
        crate::WEFT_VERSION,
    );
    out.push_str(
        "## What the application supplies\n\n\
         Weft owns arrangement; the platform keeps feel. Each of these is something this package \
         calls and the application provides, under exactly this name.\n\n\
         - `weftImageLoader` — how a picture from a URL is loaded: its cache, its decode size \
         and its placeholder are the application's own\n",
    );
    let named: Vec<String> = session
        .adapters
        .names()
        .filter_map(|name| {
            session
                .adapters
                .get(name)
                .and_then(|adapter| adapter.symbol(target))
                .map(ToOwned::to_owned)
        })
        .collect();
    for name in &named {
        use std::fmt::Write as _;
        let _ = writeln!(out, "- `{name}` — a view the platform draws its own way");
    }
    out
}

/// Copy the Weft sources a package was generated from, which is what `weft add` reads back.
fn distribute(session: &session::Session, into: &Path) -> Result<usize, String> {
    std::fs::create_dir_all(into).map_err(|error| error.to_string())?;
    let mut written = 0usize;
    for component in &session.components {
        let from = session.weft.path(&component.source);
        let name = from
            .file_name()
            .ok_or_else(|| format!("{} has no file name", from.display()))?;
        let text = std::fs::read_to_string(&from).map_err(|error| error.to_string())?;
        std::fs::write(into.join(name), text).map_err(|error| error.to_string())?;
        written += 1;
    }
    // The tokens and the adapters travel with the components: a component without them is a
    // component nothing can generate.
    for (name, from) in [
        ("tokens.json", session.weft.config.design.tokens.clone()),
        ("adapters", session.weft.config.project.adapters.clone()),
    ] {
        let path = session.weft.path(&from);
        if path.is_file() {
            let text = std::fs::read_to_string(&path).map_err(|error| error.to_string())?;
            std::fs::write(into.join(name), text).map_err(|error| error.to_string())?;
        } else if path.is_dir() {
            copy_dir(&path, &into.join(name)).map_err(|error| error.to_string())?;
        }
    }
    Ok(written)
}

fn copy_dir(from: &Path, to: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(to)?;
    for entry in std::fs::read_dir(from)? {
        let entry = entry?;
        let path = entry.path();
        let into = to.join(entry.file_name());
        if path.is_dir() {
            copy_dir(&path, &into)?;
        } else {
            std::fs::copy(&path, &into)?;
        }
    }
    Ok(())
}

use crate::build;

/// `weft add`: take the components of a packed project into this one.
///
/// A package carries the Weft sources it was generated from beside its generated output. Taking
/// those is how a feature arrives as something this project can generate for its own targets,
/// rather than as output built for somebody else's.
pub fn add(root: &Path, color: Color, from: &Path, dry_run: bool) -> ExitCode {
    let mut diagnostics = Report::new();
    let Some(project) = config::load(root, &registry::defaults(), &mut diagnostics) else {
        report::print(&diagnostics, color);
        return ExitCode::FAILURE;
    };
    // A package directory holds `weft/`; the directory itself is accepted too, so a path copied
    // from a listing works either way.
    let sources = if from.join("weft").is_dir() {
        from.join("weft")
    } else {
        from.to_path_buf()
    };
    if !sources.is_dir() {
        report::fail(
            &format!("{} is not a package", from.display()),
            "name a directory `weft pack` wrote, or the `weft` directory inside one",
        );
        return ExitCode::FAILURE;
    }

    let Some(into) = project.config.project.components.first().cloned() else {
        report::fail(
            "this project lists no components directory",
            "add one to `[project] components` in weft.config",
        );
        return ExitCode::FAILURE;
    };
    let into = project.path(&into);

    let mut taken = Vec::new();
    let Ok(entries) = std::fs::read_dir(&sources) else {
        report::fail(
            &format!("{} could not be read", sources.display()),
            "check the path and its permissions",
        );
        return ExitCode::FAILURE;
    };
    for entry in entries.filter_map(Result::ok) {
        let path = entry.path();
        let Some(name) = path
            .file_name()
            .and_then(|n| n.to_str())
            .map(ToOwned::to_owned)
        else {
            continue;
        };
        if !name.contains(".ui.") {
            continue;
        }
        let destination = into.join(&name);
        if destination.exists() {
            report::fail(
                &format!("{name} is already in this project"),
                "remove it first, or rename the one being added",
            );
            return ExitCode::FAILURE;
        }
        taken.push((path, destination, name));
    }

    if taken.is_empty() {
        report::fail(
            &format!("{} holds no components", sources.display()),
            "a packed project writes its sources under `weft`",
        );
        return ExitCode::FAILURE;
    }

    for (_, _, name) in &taken {
        report::done(&format!("  {name}"));
    }
    if dry_run {
        report::done(&format!(
            "{} would be taken into {}",
            taken.len(),
            into.display()
        ));
        return ExitCode::SUCCESS;
    }
    if let Err(error) = std::fs::create_dir_all(&into) {
        report::fail(&error.to_string(), "check the directory is writable");
        return ExitCode::FAILURE;
    }
    for (from, to, _) in &taken {
        if let Err(error) = std::fs::copy(from, to) {
            report::fail(&error.to_string(), "check the directory is writable");
            return ExitCode::FAILURE;
        }
    }
    report::done(&format!("took {} into {}", taken.len(), into.display()));
    report::done("Next: `weft check`, then `weft build`.");
    ExitCode::SUCCESS
}

/// `weft remove`: take a component back out of this project.
pub fn remove(root: &Path, color: Color, component: &str) -> ExitCode {
    let mut diagnostics = Report::new();
    let Some(project) = config::load(root, &registry::defaults(), &mut diagnostics) else {
        report::print(&diagnostics, color);
        return ExitCode::FAILURE;
    };
    let mut removed = Vec::new();
    for directory in &project.config.project.components {
        let directory = project.path(directory);
        let Ok(entries) = std::fs::read_dir(&directory) else {
            continue;
        };
        for entry in entries.filter_map(Result::ok) {
            let path = entry.path();
            let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
                continue;
            };
            if name.split('.').next() == Some(component) && name.contains(".ui.") {
                removed.push(path);
            }
        }
    }
    if removed.is_empty() {
        report::fail(
            &format!("nothing in this project is called `{component}`"),
            "run `weft project describe` to see what it holds",
        );
        return ExitCode::FAILURE;
    }
    for path in &removed {
        if let Err(error) = std::fs::remove_file(path) {
            report::fail(&error.to_string(), "check the file's permissions");
            return ExitCode::FAILURE;
        }
        report::done(&format!("  removed {}", path.display()));
    }
    report::done("Next: `weft build`, which takes the generated files with it.");
    ExitCode::SUCCESS
}
