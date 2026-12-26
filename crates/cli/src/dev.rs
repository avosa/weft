//! `weft dev`: watch the sources and regenerate, so Xcode Previews, Compose Preview and Vite
//! hot reload all pick the change up.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::{Duration, SystemTime};

use diag::{Color, Report};

use crate::{build, check, report};

/// How often the watcher looks.
///
/// Polling rather than subscribing: a file notification differs on every platform and every
/// editor writes differently, and a quarter of a second is below what anybody notices.
const INTERVAL: Duration = Duration::from_millis(250);

/// What was last seen on disk, so a change is a comparison rather than a guess.
type Seen = BTreeMap<PathBuf, SystemTime>;

/// Run the command until it is interrupted.
pub fn run(root: &Path, color: Color, once: bool) -> ExitCode {
    let mut diagnostics = Report::new();
    let Some(project) = config::load(root, &registry::defaults(), &mut diagnostics) else {
        report::print(&diagnostics, color);
        return ExitCode::FAILURE;
    };
    let registry = registry::build();

    report::done(&format!(
        "weft {} watching {}",
        crate::WEFT_VERSION,
        project.root.display()
    ));
    for directory in &project.config.project.components {
        report::done(&format!("  {}", project.path(directory).display()));
    }
    report::done(&format!(
        "  {}",
        project.path(&project.config.design.tokens).display()
    ));
    report::done("");

    let mut seen = look(&project, &registry);
    // One session, held open for as long as the watch runs: a save re-reads the files whose bytes
    // actually moved and checks what that change could have reached, rather than reading the whole
    // project again every quarter of a second.
    let mut session = {
        let mut report = Report::new();
        let opened = session::Session::open(root, &mut report);
        report::print(&report, color);
        opened
    };
    generate(root, color, std::collections::BTreeSet::new());

    if once {
        return ExitCode::SUCCESS;
    }

    loop {
        std::thread::sleep(INTERVAL);
        let now = look(&project, &registry);
        if now == seen {
            continue;
        }
        for line in changes(&seen, &now) {
            report::done(&line);
        }
        seen = now;
        if let Some(open) = session.as_mut() {
            let mut report = Report::new();
            let pass = open.refresh(&mut report);
            report::print(&report, color);
            if !pass.moved {
                report::done("  nothing the targets would write differently");
                report::done("");
                continue;
            }
            report::done(&format!(
                "  {}",
                pass.changed.iter().cloned().collect::<Vec<_>>().join(", ")
            ));
            // Only what moved is written again. Everything else on disk is already exactly what
            // this Weft would write, which the clean comparison in the gate is there to prove.
            generate(root, color, pass.changed);
            continue;
        }
        generate(root, color, std::collections::BTreeSet::new());
    }
}

/// Every file a change would matter in, with when it was last written.
fn look(project: &config::Project, registry: &plugin::Registry) -> Seen {
    let mut seen = Seen::new();
    let mut note = |path: PathBuf| {
        if let Ok(time) = std::fs::metadata(&path).and_then(|data| data.modified()) {
            seen.insert(path, time);
        }
    };
    for source in check::sources(project, registry) {
        note(source);
    }
    for (file, _, _) in project.config.design.token_layers(&project.root) {
        note(file);
    }
    let adapters = project.path(&project.config.project.adapters);
    if let Ok(entries) = std::fs::read_dir(adapters) {
        for entry in entries.filter_map(Result::ok) {
            note(entry.path());
        }
    }
    note(project.config_path());
    seen
}

/// What changed between two looks, as lines to print.
pub fn changes(before: &Seen, after: &Seen) -> Vec<String> {
    let mut lines = Vec::new();
    for (path, time) in after {
        match before.get(path) {
            Some(previous) if previous == time => {}
            Some(_) => lines.push(format!("  changed  {}", path.display())),
            None => lines.push(format!("  added    {}", path.display())),
        }
    }
    for path in before.keys() {
        if !after.contains_key(path) {
            lines.push(format!("  removed  {}", path.display()));
        }
    }
    lines.sort();
    lines
}

/// Regenerate, reporting whatever the build reports.
fn generate(root: &Path, color: Color, changed: std::collections::BTreeSet<String>) {
    let before = std::time::Instant::now();
    let code = build::run(
        root,
        color,
        &build::Options {
            changed,
            ..build::Options::default()
        },
    );
    let elapsed = before.elapsed();
    if code == ExitCode::SUCCESS {
        report::done(&format!("  in {} ms", elapsed.as_millis()));
    }
    report::done("");
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp() -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "weft-dev-{}-{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn reports_what_was_added_changed_and_removed() {
        let early = SystemTime::UNIX_EPOCH;
        let late = early + Duration::from_secs(1);
        let mut before = Seen::new();
        before.insert(PathBuf::from("a.ui.vue"), early);
        before.insert(PathBuf::from("gone.ui.vue"), early);
        let mut after = Seen::new();
        after.insert(PathBuf::from("a.ui.vue"), late);
        after.insert(PathBuf::from("new.ui.vue"), late);

        let lines = changes(&before, &after);
        assert_eq!(lines.len(), 3);
        assert!(
            lines.iter().any(|line| line.contains("changed  a.ui.vue")),
            "{lines:?}"
        );
        assert!(
            lines
                .iter()
                .any(|line| line.contains("added    new.ui.vue")),
            "{lines:?}"
        );
        assert!(
            lines
                .iter()
                .any(|line| line.contains("removed  gone.ui.vue")),
            "{lines:?}"
        );
    }

    #[test]
    fn nothing_changing_reports_nothing() {
        let mut seen = Seen::new();
        seen.insert(PathBuf::from("a.ui.vue"), SystemTime::UNIX_EPOCH);
        assert_eq!(changes(&seen, &seen.clone()), Vec::<String>::new());
    }

    #[test]
    fn the_watcher_sees_every_file_a_change_would_matter_in() {
        let dir = temp();
        assert_eq!(
            crate::init::run(&dir, Color::Never, false, None),
            ExitCode::SUCCESS
        );
        let mut diagnostics = Report::new();
        let project =
            config::load(&dir, &registry::defaults(), &mut diagnostics).expect("no project");
        let seen = look(&project, &registry::build());
        let names: Vec<String> = seen.keys().map(|path| path.display().to_string()).collect();
        assert!(
            names.iter().any(|name| name.ends_with("Greeting.ui.vue")),
            "{names:?}"
        );
        assert!(
            names.iter().any(|name| name.ends_with("tokens.json")),
            "{names:?}"
        );
        assert!(
            names.iter().any(|name| name.ends_with("weft.config")),
            "{names:?}"
        );
    }

    #[test]
    fn one_pass_generates_and_returns() {
        let dir = temp();
        assert_eq!(
            crate::init::run(&dir, Color::Never, false, None),
            ExitCode::SUCCESS
        );
        assert_eq!(run(&dir, Color::Never, true), ExitCode::SUCCESS);
        assert!(dir.join("generated").exists() || dir.join("ios").exists());
    }
}
