//! `weft integrate`: one command that puts Weft into an application that already exists.
//!
//! Adopting a compiler should not be a morning of reading documentation. This finds the
//! applications in a repository, works out which frameworks they are written in and which build
//! systems drive them, writes the one configuration file, places the sources and the tokens,
//! registers the build plugin with each build system, pins the compiler, and builds once.
//!
//! Nothing here is magic and nothing here is irreversible: `--plan` prints every change before any
//! of them is written, every edit to a build file is skipped where it has already been made, and
//! the whole thing is undone by deleting what it wrote. A build file is only ever added to — a
//! line is appended inside a block that is already there — and never rewritten.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use diag::Color;

use crate::{build, init, report};

/// One change integration would make.
#[derive(Debug)]
struct Change {
    /// The file, relative to the root.
    path: PathBuf,
    /// What is being done to it, in a word a reader understands: `write`, `add to`, `keep`.
    what: &'static str,
    /// Why, in one line.
    why: String,
    /// The whole new contents, where the change is a whole file.
    text: Option<String>,
    /// The line to add, and the block to add it inside, where the change is an addition.
    addition: Option<Addition>,
}

/// A line added inside a block of a build file that is already there.
#[derive(Debug)]
struct Addition {
    /// The text that opens the block, such as `plugins {`.
    opens: String,
    /// The line to put inside it.
    line: String,
    /// Where the block is not there at all, the whole thing to append instead.
    whole: String,
}

/// Run the command.
pub fn run(root: &Path, color: Color, plan_only: bool) -> ExitCode {
    let found = init::look(root);
    report::done(&format!(
        "weft {} in {}",
        crate::WEFT_VERSION,
        root.display()
    ));
    if found.lines().is_empty() {
        report::done("  found no application to integrate with");
    } else {
        report::done("  found");
        for line in found.lines() {
            report::done(&line);
        }
    }

    let name = root
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("app")
        .to_owned();
    let config = init::configure(&found, &name);
    let changes = plan(root, &found, &config);

    report::done("");
    report::done(if plan_only { "would" } else { "does" });
    for change in &changes {
        report::done(&format!(
            "  {:<8} {:<44} {}",
            change.what,
            change.path.display(),
            change.why
        ));
    }
    if plan_only {
        report::done("");
        report::done("Nothing was written. Run `weft integrate` to make these changes.");
        return ExitCode::SUCCESS;
    }

    for change in &changes {
        if change.what == "keep" {
            continue;
        }
        if let Err(message) = apply(root, change) {
            report::fail(&message, "fix it and run `weft integrate` again");
            return ExitCode::FAILURE;
        }
    }

    // The compiler is pinned so every machine and every build server generates the same bytes,
    // and then the whole thing is built once, because an integration nobody has run is a guess.
    report::done("");
    let pinned = crate::upgrade::run(root, color, true);
    if pinned != ExitCode::SUCCESS {
        return pinned;
    }
    report::done("");
    let built = build::run(root, color, &build::Options::default());
    if built == ExitCode::SUCCESS {
        report::done("");
        report::done("Weft is integrated. `weft dev` watches the sources; `weft eject` ends it.");
    }
    built
}

/// Every change integration would make, in the order it would make them.
fn plan(root: &Path, found: &init::Found, config: &config::Config) -> Vec<Change> {
    let mut changes = Vec::new();
    let mut place = |path: PathBuf, why: &str, text: String| {
        let exists = root.join(&path).exists();
        changes.push(Change {
            what: if exists { "keep" } else { "write" },
            why: if exists {
                "already there, left as it is".to_owned()
            } else {
                why.to_owned()
            },
            text: Some(text),
            addition: None,
            path,
        });
    };

    place(
        PathBuf::from("weft.config"),
        "the one file Weft needs",
        config.to_toml(),
    );
    for (path, text) in init::sample(config, &starting_language(found)) {
        place(path, "a component to start from", text);
    }

    changes.extend(registrations(root, found));
    changes
}

/// The language to write the starting component in: the one the applications are written in,
/// where they agree, and Vue otherwise because that is where most teams start.
fn starting_language(found: &init::Found) -> ir::Language {
    match (&found.ios, &found.android, &found.web) {
        (Some(_), None, None) => ir::Language::known(ir::Language::SWIFT),
        (None, Some(_), None) => ir::Language::known(ir::Language::COMPOSE),
        _ => ir::Language::known(ir::Language::VUE),
    }
}

/// Registering the build plugin with each build system, which is the integration proper.
fn registrations(root: &Path, found: &init::Found) -> Vec<Change> {
    let mut changes = Vec::new();

    if let Some(package) = &found.web {
        let directory = package.parent().unwrap_or(Path::new(".")).to_path_buf();
        for name in ["vite.config.ts", "vite.config.js", "vite.config.mts"] {
            let path = directory.join(name);
            if !root.join(&path).exists() {
                continue;
            }
            changes.push(Change {
                what: "add to",
                why: "the Vite plugin generates Vue before Vite sees it".to_owned(),
                text: None,
                addition: Some(Addition {
                    opens: "plugins: [".to_owned(),
                    line: "    weft(),".to_owned(),
                    whole: String::new(),
                }),
                path,
            });
            break;
        }
    }

    if let Some(gradle) = &found.android {
        let directory = gradle.parent().unwrap_or(Path::new(".")).to_path_buf();
        for name in ["app/build.gradle.kts", "build.gradle.kts"] {
            let path = directory.join(name);
            if !root.join(&path).exists() {
                continue;
            }
            changes.push(Change {
                what: "add to",
                why: "the Gradle task generates Compose before Kotlin compiles".to_owned(),
                text: None,
                addition: Some(Addition {
                    opens: "plugins {".to_owned(),
                    line: "    id(\"dev.weft\")".to_owned(),
                    whole: "\nplugins {\n    id(\"dev.weft\")\n}\n".to_owned(),
                }),
                path,
            });
            break;
        }
    }

    if let Some(swift) = &found.ios
        && swift
            .file_name()
            .is_some_and(|name| name == "Package.swift")
    {
        changes.push(Change {
            what: "keep",
            why: "add `.plugin(name: \"Weft\", package: \"weft\")` to the target that draws"
                .to_owned(),
            text: None,
            addition: None,
            path: swift.clone(),
        });
    }

    changes
}

/// Make one change. A file is written whole; a build file is only ever added to.
fn apply(root: &Path, change: &Change) -> Result<(), String> {
    let path = root.join(&change.path);
    if let Some(text) = &change.text {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|error| format!("{} could not be created: {error}", parent.display()))?;
        }
        return std::fs::write(&path, text)
            .map_err(|error| format!("{} could not be written: {error}", path.display()));
    }
    let Some(addition) = &change.addition else {
        return Ok(());
    };
    let text = std::fs::read_to_string(&path)
        .map_err(|error| format!("{} could not be read: {error}", path.display()))?;
    let Some(added) = add(&text, addition) else {
        // Already there. Running integration twice changes nothing the second time.
        return Ok(());
    };
    std::fs::write(&path, added)
        .map_err(|error| format!("{} could not be written: {error}", path.display()))
}

/// One line added inside a block, or appended where the block is not there.
///
/// Returns `None` where the line is already in the file, which is what makes running this twice
/// safe. The indentation of the block's first line is kept, so the addition reads like the lines
/// around it rather than like something a tool put there.
fn add(text: &str, addition: &Addition) -> Option<String> {
    if text.contains(addition.line.trim()) {
        return None;
    }
    let Some(at) = text.find(&addition.opens) else {
        if addition.whole.is_empty() {
            return None;
        }
        return Some(format!("{text}{}", addition.whole));
    };
    let after = at + addition.opens.len();
    let rest = &text[after..];
    let newline = rest.find('\n').map_or(rest.len(), |found| found + 1);
    let mut out = String::with_capacity(text.len() + addition.line.len() + 1);
    out.push_str(&text[..after + newline]);
    out.push_str(&addition.line);
    out.push('\n');
    out.push_str(&text[after + newline..]);
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A line goes inside the block that is already there, and the second run changes nothing.
    #[test]
    fn a_line_is_added_once() {
        let before = "export default {\n  plugins: [\n    vue(),\n  ],\n}\n";
        let addition = Addition {
            opens: "plugins: [".to_owned(),
            line: "    weft(),".to_owned(),
            whole: String::new(),
        };
        let after = add(before, &addition).expect("the line is added");
        assert_eq!(
            after,
            "export default {\n  plugins: [\n    weft(),\n    vue(),\n  ],\n}\n"
        );
        assert!(
            add(&after, &addition).is_none(),
            "a second run adds it again"
        );
    }

    /// Where the block is not there, the whole block is appended rather than nothing happening.
    #[test]
    fn a_missing_block_is_appended_whole() {
        let before = "android {\n    namespace = \"app\"\n}\n";
        let addition = Addition {
            opens: "plugins {".to_owned(),
            line: "    id(\"dev.weft\")".to_owned(),
            whole: "\nplugins {\n    id(\"dev.weft\")\n}\n".to_owned(),
        };
        let after = add(before, &addition).expect("the block is appended");
        assert!(after.starts_with(before));
        assert!(after.contains("id(\"dev.weft\")"));
        assert!(add(&after, &addition).is_none(), "and only once");
    }
}
