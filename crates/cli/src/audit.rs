//! `weft audit`: read-only. What already fits the subset, and what does not.
//!
//! Before anybody converts a component, this says how much of an existing codebase would come
//! across unchanged, so a migration target is a number rather than a hope.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use diag::{Code, Color, Report};
use ir::Language;

use crate::{registry, report};

/// What an audit found.
#[derive(Debug, Default)]
pub struct Audit {
    /// Files that read cleanly.
    pub passed: Vec<PathBuf>,
    /// Files that did not, with the first reason each.
    pub failed: Vec<(PathBuf, Code, String)>,
    /// Files no reader in this build recognises.
    pub unread: Vec<PathBuf>,
}

impl Audit {
    /// How many files were looked at.
    pub fn total(&self) -> usize {
        self.passed.len() + self.failed.len()
    }

    /// What fraction read cleanly, as a whole percentage.
    pub fn share(&self) -> u32 {
        if self.total() == 0 {
            return 0;
        }
        let passed = u32::try_from(self.passed.len()).unwrap_or(u32::MAX);
        let total = u32::try_from(self.total()).unwrap_or(1);
        passed * 100 / total
    }

    /// Every reason a file was turned away, most common first.
    pub fn reasons(&self) -> Vec<(Code, usize)> {
        let mut counted: BTreeMap<Code, usize> = BTreeMap::new();
        for (_, code, _) in &self.failed {
            *counted.entry(*code).or_default() += 1;
        }
        let mut ordered: Vec<(Code, usize)> = counted.into_iter().collect();
        ordered.sort_by_key(|(code, count)| (std::cmp::Reverse(*count), *code));
        ordered
    }
}

/// Read every file under `directory` without changing anything.
pub fn audit(directory: &Path, language: Option<&Language>) -> Audit {
    let registry = registry::build();
    let mut found = Vec::new();
    walk(directory, &mut found);

    let mut audit = Audit::default();
    for path in found {
        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or_default();
        let Some(reader) = registry.reader_for(name) else {
            audit.unread.push(path);
            continue;
        };
        if let Some(wanted) = language
            && &reader.language() != wanted
        {
            continue;
        }
        let Ok(text) = std::fs::read_to_string(&path) else {
            continue;
        };
        let mut report = Report::new();
        let component = reader.read(&path, &text, &mut report);
        match component {
            Some(_) if !report.has_errors() => audit.passed.push(path),
            _ => {
                let first = report
                    .diagnostics()
                    .iter()
                    .find(|d| d.is_error())
                    .map(|d| (d.code, d.message.clone()));
                match first {
                    Some((code, message)) => audit.failed.push((path, code, message)),
                    None => audit.passed.push(path),
                }
            }
        }
    }
    audit
}

/// Every file under a directory, in a stable order.
fn walk(directory: &Path, found: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(directory) else {
        return;
    };
    let mut children: Vec<PathBuf> = entries.filter_map(Result::ok).map(|e| e.path()).collect();
    children.sort();
    for child in children {
        // A dependency directory is not a codebase anybody is converting.
        if child
            .file_name()
            .and_then(|n| n.to_str())
            .is_some_and(|name| {
                name == "node_modules"
                    || name == "target"
                    || name == "build"
                    || name.starts_with('.')
            })
        {
            continue;
        }
        if child.is_dir() {
            walk(&child, found);
        } else {
            found.push(child);
        }
    }
}

/// Run the command.
pub fn run(root: &Path, directory: &Path, language: Option<String>, color: Color) -> ExitCode {
    let language = match language.map(|name| name.parse::<Language>()) {
        Some(Ok(language)) => Some(language),
        Some(Err(error)) => {
            report::fail(&error.to_string(), "name a language, such as `vue`");
            return ExitCode::FAILURE;
        }
        None => None,
    };

    let full = if directory.is_absolute() {
        directory.to_path_buf()
    } else {
        root.join(directory)
    };
    if !full.is_dir() {
        report::fail(
            &format!("{} is not a directory", full.display()),
            "name a directory holding components",
        );
        return ExitCode::FAILURE;
    }

    let audit = audit(&full, language.as_ref());
    if audit.total() == 0 {
        report::done(&format!(
            "{}: nothing a reader in this build recognises",
            full.display()
        ));
        if !audit.unread.is_empty() {
            report::done(&format!(
                "  {} other file{} were skipped",
                audit.unread.len(),
                if audit.unread.len() == 1 { "" } else { "s" }
            ));
        }
        return ExitCode::SUCCESS;
    }

    report::done(&format!(
        "{}: {} of {} read cleanly ({}%)",
        full.display(),
        audit.passed.len(),
        audit.total(),
        audit.share()
    ));
    if !audit.failed.is_empty() {
        report::done("");
        report::done("what stopped the rest");
        for (code, count) in audit.reasons() {
            report::done(&format!("  {count:>4}  {code}  {}", code.title()));
        }
        report::done("");
        report::done("Run `weft explain <code>` for any of those, and `weft import` on a file");
        report::done("that reads cleanly.");
    }
    let _ = color;
    ExitCode::SUCCESS
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp() -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "weft-audit-{}-{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    const GOOD: &str = "<script setup lang=\"ts\">\nconst props = defineProps<{ title: string }>()\
         \n</script>\n<template><Text>{{ title }}</Text></template>";

    const BAD: &str = "<script setup lang=\"ts\"></script>\n\
         <template><div><Text>hi</Text></div></template>";

    #[test]
    fn counts_what_reads_cleanly_and_what_does_not() {
        let dir = temp();
        std::fs::write(dir.join("Good.ui.vue"), GOOD).unwrap();
        std::fs::write(dir.join("Bad.ui.vue"), BAD).unwrap();
        let audit = audit(&dir, None);
        assert_eq!(audit.passed.len(), 1);
        assert_eq!(audit.failed.len(), 1);
        assert_eq!(audit.total(), 2);
        assert_eq!(audit.share(), 50);
        assert_eq!(audit.reasons()[0].0, Code::RawHtmlTag);
    }

    #[test]
    fn a_file_no_reader_claims_is_counted_apart() {
        let dir = temp();
        std::fs::write(dir.join("Good.ui.vue"), GOOD).unwrap();
        std::fs::write(dir.join("notes.md"), "# notes").unwrap();
        let audit = audit(&dir, None);
        assert_eq!(audit.total(), 1);
        assert_eq!(audit.unread.len(), 1);
    }

    #[test]
    fn a_dependency_directory_is_never_walked() {
        let dir = temp();
        std::fs::create_dir_all(dir.join("node_modules")).unwrap();
        std::fs::write(dir.join("node_modules/Dep.ui.vue"), GOOD).unwrap();
        std::fs::write(dir.join("Good.ui.vue"), GOOD).unwrap();
        assert_eq!(audit(&dir, None).total(), 1);
    }

    #[test]
    fn an_empty_directory_reads_as_nothing_rather_than_as_zero_per_cent() {
        let dir = temp();
        let audit = audit(&dir, None);
        assert_eq!(audit.total(), 0);
        assert_eq!(audit.share(), 0);
    }

    #[test]
    fn a_language_narrows_what_is_looked_at() {
        let dir = temp();
        std::fs::write(dir.join("Good.ui.vue"), GOOD).unwrap();
        let swift = Language::known(Language::SWIFT);
        assert_eq!(audit(&dir, Some(&swift)).total(), 0);
        let vue = Language::known(Language::VUE);
        assert_eq!(audit(&dir, Some(&vue)).total(), 1);
    }

    #[test]
    fn the_command_refuses_a_path_that_is_not_a_directory() {
        let dir = temp();
        std::fs::write(dir.join("Good.ui.vue"), GOOD).unwrap();
        assert_eq!(
            run(&dir, Path::new("Good.ui.vue"), None, Color::Never),
            ExitCode::FAILURE
        );
        assert_eq!(
            run(&dir, Path::new("."), None, Color::Never),
            ExitCode::SUCCESS
        );
    }
}
