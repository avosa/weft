//! `weft upgrade`: resolve the profile the project actually has, write the lock, and show what
//! the generated code would become.
//!
//! One command for any upgrade, of a toolchain or of Weft itself. It never changes a source
//! file silently: it reports the diff and leaves the decision with the team.

use std::path::Path;
use std::process::ExitCode;

use config::Lock;
use diag::{Color, Report};
use ir::IR_VERSION;

use crate::{build, report};

/// Run the command.
pub fn run(root: &Path, color: Color, write: bool) -> ExitCode {
    let mut diagnostics = Report::new();
    let Some(project) = config::load(root, &registry::defaults(), &mut diagnostics) else {
        report::print(&diagnostics, color);
        return ExitCode::FAILURE;
    };

    let toolchains = registry::toolchains();
    let resolved = config::resolve_auto(&project, &toolchains);
    let mut lock = Lock::new(crate::WEFT_VERSION, IR_VERSION, &project.config, &resolved);
    // A digest a team pinned for a released binary is theirs, not Weft's, so a rewrite keeps it.
    if let Some(existing) = project.lock.as_ref() {
        lock.keep_binaries(existing);
    }

    report::done(&format!(
        "weft {} in {}",
        crate::WEFT_VERSION,
        project.root.display()
    ));
    report::done("resolved");
    for key in toolchains.keys() {
        let found = resolved
            .iter()
            .find(|(name, _)| *name == key)
            .map(|(_, v)| v);
        let was = project.lock.as_ref().and_then(|lock| lock.resolved(key));
        let line = match (found, was) {
            (Some(now), Some(before)) if *now == before => format!("{now}"),
            (Some(now), Some(before)) => format!("{before} -> {now}"),
            (Some(now), None) => format!("{now} (new)"),
            (None, Some(before)) => format!("{before} -> not found"),
            (None, None) => "not found in this project".to_owned(),
        };
        report::done(&format!("  {key:<16} {line}"));
    }

    let stale = project.lock.as_ref().is_none_or(|existing| {
        existing.weft != lock.weft
            || existing.resolved != lock.resolved
            || !existing.matches(&project.config)
    });

    if !write {
        report::done("");
        if stale {
            report::done("weft.lock is out of date. Run `weft upgrade --write` to rewrite it,");
            report::done("then `weft build` and review the diff.");
        } else {
            report::done("weft.lock is current.");
        }
        // What the generated code would become, without writing any of it.
        return build::run(
            root,
            color,
            &build::Options {
                dry_run: true,
                ..build::Options::default()
            },
        );
    }

    let path = project.lock_path();
    if let Err(error) = std::fs::write(&path, lock.to_toml()) {
        report::fail(
            &format!("{} could not be written: {error}", path.display()),
            "check the directory is writable",
        );
        return ExitCode::FAILURE;
    }
    report::done("");
    report::done(&format!("wrote {}", path.display()));
    report::done("Next: `weft build`, then review the diff before committing it.");
    ExitCode::SUCCESS
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;

    fn temp() -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "weft-upgrade-{}-{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn reporting_writes_no_lock() {
        let dir = temp();
        assert_eq!(
            crate::init::run(&dir, Color::Never, false, None),
            ExitCode::SUCCESS
        );
        assert_eq!(run(&dir, Color::Never, false), ExitCode::SUCCESS);
        assert!(!dir.join("weft.lock").exists());
    }

    #[test]
    fn writing_pins_the_release_the_ir_and_the_profile() {
        let dir = temp();
        assert_eq!(
            crate::init::run(&dir, Color::Never, false, None),
            ExitCode::SUCCESS
        );
        assert_eq!(run(&dir, Color::Never, true), ExitCode::SUCCESS);
        let text = std::fs::read_to_string(dir.join("weft.lock")).unwrap();
        let lock: Lock = toml::from_str(&text).unwrap();
        assert_eq!(lock.weft, crate::WEFT_VERSION);
        assert_eq!(lock.ir, IR_VERSION);
        assert!(lock.resolved.contains_key("ios_min"), "{:?}", lock.resolved);
        assert!(text.contains("Commit this file"), "{text}");
    }

    #[test]
    fn a_lock_written_twice_from_the_same_project_is_the_same_lock() {
        let dir = temp();
        assert_eq!(
            crate::init::run(&dir, Color::Never, false, None),
            ExitCode::SUCCESS
        );
        assert_eq!(run(&dir, Color::Never, true), ExitCode::SUCCESS);
        let first = std::fs::read_to_string(dir.join("weft.lock")).unwrap();
        assert_eq!(run(&dir, Color::Never, true), ExitCode::SUCCESS);
        assert_eq!(
            std::fs::read_to_string(dir.join("weft.lock")).unwrap(),
            first
        );
    }

    #[test]
    fn a_project_with_no_config_is_refused() {
        let dir = temp();
        assert_eq!(run(&dir, Color::Never, false), ExitCode::FAILURE);
    }
}
