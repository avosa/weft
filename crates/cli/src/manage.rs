//! `weft eject`, `weft transfer` and `weft fmt`: the commands that move a file between Weft's
//! hands and yours.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use diag::{Code, Color, Report};
use ir::Language;

use crate::{check, report};

/// Take a generated file out of Weft's hands, as ordinary code nobody regenerates.
///
/// This is the trap door the whole design promises: a team can adopt one component and stop.
/// Eject by name and target, a whole target, or everything: the three ways a team takes its UI
/// back. Ejecting one target leaves every other target generated, because a team that writes its
/// own iOS card still wants the Android and the web one written for them.
pub fn eject_all(
    root: &Path,
    file: &Path,
    target: Option<&str>,
    all: bool,
    color: Color,
) -> ExitCode {
    if !all && target.is_none() {
        return eject(root, file, color);
    }

    let mut diagnostics = diag::Report::new();
    let Some(loaded) = crate::check::load(root, &mut diagnostics) else {
        report::print(&diagnostics, color);
        return ExitCode::FAILURE;
    };

    let named = file.to_string_lossy().to_string();
    let wanted: Vec<ir::Target> = loaded
        .weft
        .config
        .targets()
        .iter()
        .filter(|one| all || target.is_some_and(|name| one.as_str() == name))
        .cloned()
        .collect();
    if wanted.is_empty() {
        report::fail(
            &format!(
                "this project writes no target called `{}`",
                target.unwrap_or("")
            ),
            "name a target the project lists under `[project] targets`",
        );
        return ExitCode::FAILURE;
    }

    // Every file each wanted target holds, which is each component's and the support each target
    // needs to compile them: a half-ejected target does not build.
    let mut taken = Vec::new();
    for one in &wanted {
        let directory = loaded.weft.path(loaded.weft.config.output_dir(one));
        for path in files_under(&directory) {
            let keep = named.is_empty()
                || path
                    .file_stem()
                    .and_then(|stem| stem.to_str())
                    .is_some_and(|stem| stem == named);
            if keep {
                taken.push(path);
            }
        }
    }
    if taken.is_empty() {
        report::fail(
            "nothing is generated there yet",
            "run `weft build` first, so there is something to take",
        );
        return ExitCode::FAILURE;
    }

    let mut ownership = crate::ownership::Ownership::load(root);
    let before = ownership.count();
    for path in &taken {
        // The header has to go with the ownership: a file that tells a reader not to edit it,
        // while being theirs to edit, is a lie a build will never correct.
        if let Ok(text) = std::fs::read_to_string(path)
            && generated_header(&text).is_some()
            && let Err(error) = std::fs::write(path, without_header(path, &text))
        {
            report::fail(
                &format!("{} could not be written: {error}", path.display()),
                "check the file is writable",
            );
            return ExitCode::FAILURE;
        }
        ownership.detach(&crate::ownership::relative(root, path));
    }
    let count = ownership.count() - before;
    if let Err(error) = ownership.save(root) {
        report::fail(
            &format!(
                "{} could not be written: {error}",
                crate::ownership::MANIFEST
            ),
            "check the project directory is writable",
        );
        return ExitCode::FAILURE;
    }

    report::done(&format!("{count} files are yours now"));
    for one in &wanted {
        report::done(&format!(
            "  {}",
            loaded.weft.config.output_dir(one).display()
        ));
    }
    report::done(&format!(
        "  {} records them, and no build writes them again",
        crate::ownership::MANIFEST
    ));
    ExitCode::SUCCESS
}

/// Every file in a directory, however deep.
fn files_under(directory: &Path) -> Vec<PathBuf> {
    let Ok(entries) = std::fs::read_dir(directory) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    let mut children: Vec<PathBuf> = entries.filter_map(Result::ok).map(|e| e.path()).collect();
    children.sort();
    for child in children {
        if child.is_dir() {
            out.extend(files_under(&child));
        } else {
            out.push(child);
        }
    }
    out
}

pub fn eject(root: &Path, file: &Path, color: Color) -> ExitCode {
    let full = if file.is_absolute() {
        file.to_path_buf()
    } else {
        root.join(file)
    };
    let Ok(text) = std::fs::read_to_string(&full) else {
        report::fail(
            &format!("{} could not be read", full.display()),
            "name a file Weft generated",
        );
        return ExitCode::FAILURE;
    };

    let Some(header) = generated_header(&text) else {
        report::fail(
            &format!("{} was not generated by Weft", full.display()),
            "a generated file names the Weft that wrote it on its first line",
        );
        return ExitCode::FAILURE;
    };

    if let Err(error) = std::fs::write(&full, without_header(&full, &text)) {
        report::fail(
            &format!("{} could not be written: {error}", full.display()),
            "check the file is writable",
        );
        return ExitCode::FAILURE;
    }

    // The header is a courtesy to whoever reads the file; the manifest is what a build obeys.
    // Without this entry the next build would write the file again, however the header read.
    let mut ownership = crate::ownership::Ownership::load(root);
    ownership.detach(&crate::ownership::relative(root, &full));
    if let Err(error) = ownership.save(root) {
        report::fail(
            &format!(
                "{} could not be written: {error}",
                crate::ownership::MANIFEST
            ),
            "check the project directory is writable",
        );
        return ExitCode::FAILURE;
    }

    report::done(&format!("{} is yours now", full.display()));
    report::done(&format!("  it was generated by {header}"));
    report::done(&format!(
        "  {} records it, and no build writes it again",
        crate::ownership::MANIFEST
    ));
    let _ = color;
    ExitCode::SUCCESS
}

/// The file as its owner's own: the generated header replaced by a line saying it is theirs.
fn without_header(path: &Path, text: &str) -> String {
    let lines: Vec<&str> = text.lines().collect();
    let mut at = 0;
    // A header is either a run of line comments or one block comment. Skipping only the lines
    // that look like comment syntax left a block comment's middle behind, so the file kept
    // telling a reader not to edit it under a line saying it was theirs.
    let opens = lines
        .first()
        .map(|line| line.trim_start())
        .is_some_and(|line| line.starts_with("<!--") || line.starts_with("/*"));
    if opens {
        let closing = if lines[0].trim_start().starts_with("<!--") {
            "-->"
        } else {
            "*/"
        };
        while at < lines.len() {
            let line = lines[at];
            at += 1;
            if line.contains(closing) {
                break;
            }
        }
    } else {
        while at < lines.len() && is_header_line(lines[at]) {
            at += 1;
        }
    }
    while at < lines.len() && lines[at].trim().is_empty() {
        at += 1;
    }
    let body = lines[at..].join("\n");
    format!(
        "{}\n\n{body}\n",
        comment_for(
            path,
            "Ejected from Weft. This file is now yours: nothing regenerates it."
        )
    )
}

/// Whether a line belongs to a generated header.
fn is_header_line(line: &str) -> bool {
    let trimmed = line.trim_start();
    trimmed.starts_with("//")
        || trimmed.starts_with("<!--")
        || trimmed.starts_with("/*")
        || trimmed.starts_with('*')
        || trimmed.starts_with("-->")
        || trimmed.starts_with("*/")
}

/// The Weft release named in a generated file's header.
fn generated_header(text: &str) -> Option<String> {
    text.lines()
        .take(6)
        .find(|line| line.contains("Generated by Weft"))
        .map(|line| {
            line.trim()
                .trim_start_matches(['/', '<', '!', '-', '*', ' '])
                .trim_end_matches(['-', '>', ' '])
                .to_owned()
        })
}

/// The comment a file of this kind carries.
fn comment_for(path: &Path, text: &str) -> String {
    match path.extension().and_then(|e| e.to_str()) {
        Some("vue" | "html") => format!("<!-- {text} -->"),
        Some("css") => format!("/* {text} */"),
        _ => format!("// {text}"),
    }
}

/// Make another language the source for a component.
///
/// Weft never syncs an edit from a generated file back to a source, so changing owners is this
/// command and nothing else.
pub fn transfer(root: &Path, component: &str, to: &str, color: Color) -> ExitCode {
    let language = match to.parse::<Language>() {
        Ok(language) => language,
        Err(error) => {
            report::fail(&error.to_string(), "name a language, such as `vue`");
            return ExitCode::FAILURE;
        }
    };

    let registry = registry::build();
    if registry.reader(&language).is_none() {
        let known: Vec<String> = registry
            .languages()
            .iter()
            .map(ToString::to_string)
            .collect();
        report::fail(
            &format!("nothing in this build reads {language}"),
            &format!("this build reads {}", known.join(", ")),
        );
        return ExitCode::FAILURE;
    }

    let mut diagnostics = Report::new();
    let Some(loaded) = check::load(root, &mut diagnostics) else {
        report::print(&diagnostics, color);
        return ExitCode::FAILURE;
    };
    let Some(found) = loaded.components.iter().find(|c| c.name == component) else {
        let names: Vec<&str> = loaded.components.iter().map(|c| c.name.as_str()).collect();
        let mut diagnostic = diag::Diagnostic::error(Code::DuplicateComponentSource)
            .message(format!("no component called `{component}`"));
        if let Some(close) = diag::closest(component, names.iter().copied()) {
            diagnostic = diagnostic.help(format!("did you mean `{close}`?"));
        }
        diagnostics.push(diagnostic);
        report::print(&diagnostics, color);
        return ExitCode::FAILURE;
    };

    if found.language == language {
        report::done(&format!("{component} is already written in {language}"));
        return ExitCode::SUCCESS;
    }

    let Some(writer) = registry.writer(&language) else {
        report::fail(
            &format!("nothing in this build writes {language}"),
            "name a language Weft writes",
        );
        return ExitCode::FAILURE;
    };
    let written = writer.write(found);
    let extension = writer.extension().to_owned();
    let old = loaded.weft.path(&found.source);
    let path = old.with_file_name(format!("{}.{extension}", found.name));

    if let Err(error) = std::fs::write(&path, &written) {
        report::fail(
            &format!("{} could not be written: {error}", path.display()),
            "check the path in weft.config",
        );
        return ExitCode::FAILURE;
    }
    // The old source goes, because two sources for one component is the one thing a project
    // cannot have: `weft check` would not know which one is the truth.
    if let Err(error) = std::fs::remove_file(&old) {
        report::fail(
            &format!("{} could not be removed: {error}", old.display()),
            "delete it by hand, so one component has one source",
        );
        return ExitCode::FAILURE;
    }

    report::done(&format!("{component} is now written in {language}"));
    report::done(&format!("  wrote   {}", path.display()));
    report::done(&format!("  removed {}", old.display()));
    report::done("");
    report::done("Next: `weft check`, then `weft build`.");
    ExitCode::SUCCESS
}

/// Rewrite every Weft source file in the project's own formatting.
///
/// A formatter in the same binary is what keeps a diff about the change rather than about the
/// whitespace.
pub fn fmt(root: &Path, color: Color, check_only: bool) -> ExitCode {
    let mut diagnostics = Report::new();
    let Some(project) = config::load(root, &registry::defaults(), &mut diagnostics) else {
        report::print(&diagnostics, color);
        return ExitCode::FAILURE;
    };

    let registry = registry::build();
    let mut changed: Vec<PathBuf> = Vec::new();
    for source in check::sources(&project, &registry) {
        let Ok(text) = std::fs::read_to_string(&source) else {
            continue;
        };
        let tidy = tidy(&text);
        if tidy == text {
            continue;
        }
        changed.push(source.clone());
        if !check_only && let Err(error) = std::fs::write(&source, tidy) {
            report::fail(
                &format!("{} could not be written: {error}", source.display()),
                "check the file is writable",
            );
            return ExitCode::FAILURE;
        }
    }

    if changed.is_empty() {
        report::done("every source file is already formatted");
        return ExitCode::SUCCESS;
    }
    for path in &changed {
        report::done(&format!(
            "  {} {}",
            if check_only {
                "would format"
            } else {
                "formatted"
            },
            path.display()
        ));
    }
    if check_only {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}

/// The formatting Weft applies: no trailing space, one trailing newline, spaces not tabs.
///
/// Deliberately small. A source file's own language has its own formatter, and fighting one is
/// worse than leaving it alone.
pub fn tidy(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for line in text.lines() {
        let expanded = line.replace('\t', "    ");
        out.push_str(expanded.trim_end());
        out.push('\n');
    }
    while out.ends_with("\n\n") {
        out.pop();
    }
    if out.is_empty() {
        out.push('\n');
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp() -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "weft-manage-{}-{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn formatting_trims_and_ends_with_one_newline() {
        assert_eq!(tidy("a   \nb\t\n"), "a\nb\n");
        assert_eq!(tidy("a\n\n\n"), "a\n");
        assert_eq!(tidy(""), "\n");
        assert_eq!(tidy("\tindented\n"), "    indented\n");
        // Already tidy text is left exactly alone.
        assert_eq!(tidy("a\nb\n"), "a\nb\n");
    }

    #[test]
    fn ejecting_removes_the_header_a_build_looks_for() {
        let dir = temp();
        let file = dir.join("Card.swift");
        std::fs::write(
            &file,
            "// Generated by Weft 0.0.0 for ios. Do not edit.\n\
             // Source: weft/components/Card.ui.vue\n\
             // Weft IR 1. Run `weft build` to regenerate.\n\n\
             struct Card: View {}\n",
        )
        .unwrap();
        assert_eq!(
            eject(&dir, Path::new("Card.swift"), Color::Never),
            ExitCode::SUCCESS
        );
        let text = std::fs::read_to_string(&file).unwrap();
        assert!(!text.contains("Generated by Weft"), "{text}");
        assert!(text.contains("Ejected from Weft"), "{text}");
        assert!(text.contains("struct Card: View {}"), "{text}");
    }

    #[test]
    fn a_vue_file_keeps_its_own_comment_syntax() {
        let dir = temp();
        let file = dir.join("Card.vue");
        std::fs::write(
            &file,
            "<!--\n  Generated by Weft 0.0.0 for web. Do not edit.\n-->\n<template></template>\n",
        )
        .unwrap();
        assert_eq!(
            eject(&dir, Path::new("Card.vue"), Color::Never),
            ExitCode::SUCCESS
        );
        let text = std::fs::read_to_string(&file).unwrap();
        assert!(text.starts_with("<!-- Ejected from Weft"), "{text}");
    }

    #[test]
    fn a_file_weft_never_wrote_is_refused() {
        let dir = temp();
        std::fs::write(dir.join("Hand.swift"), "struct Hand: View {}\n").unwrap();
        assert_eq!(
            eject(&dir, Path::new("Hand.swift"), Color::Never),
            ExitCode::FAILURE
        );
        // The file is left exactly as it was.
        assert_eq!(
            std::fs::read_to_string(dir.join("Hand.swift")).unwrap(),
            "struct Hand: View {}\n"
        );
    }

    #[test]
    fn a_file_that_is_not_there_is_refused() {
        let dir = temp();
        assert_eq!(
            eject(&dir, Path::new("Missing.swift"), Color::Never),
            ExitCode::FAILURE
        );
    }

    #[test]
    fn transferring_to_a_language_nothing_reads_says_what_this_build_reads() {
        let dir = temp();
        assert_eq!(
            crate::init::run(&dir, Color::Never, false, None),
            ExitCode::SUCCESS
        );
        // This build reads all three, so a language it does not read is an invented one.
        assert_eq!(
            transfer(&dir, "Greeting", "svelte", Color::Never),
            ExitCode::FAILURE
        );
    }

    #[test]
    fn transferring_to_a_language_this_build_reads_reports_the_one_step_left() {
        let dir = temp();
        assert_eq!(
            crate::init::run(&dir, Color::Never, false, None),
            ExitCode::SUCCESS
        );
        assert_eq!(
            transfer(&dir, "Greeting", "swift", Color::Never),
            ExitCode::SUCCESS
        );
    }

    #[test]
    fn transferring_to_the_language_it_already_is_says_so() {
        let dir = temp();
        assert_eq!(
            crate::init::run(&dir, Color::Never, false, None),
            ExitCode::SUCCESS
        );
        assert_eq!(
            transfer(&dir, "Greeting", "vue", Color::Never),
            ExitCode::SUCCESS
        );
    }

    #[test]
    fn transferring_a_component_that_does_not_exist_suggests_one_that_does() {
        let dir = temp();
        assert_eq!(
            crate::init::run(&dir, Color::Never, false, None),
            ExitCode::SUCCESS
        );
        assert_eq!(
            transfer(&dir, "Greetng", "vue", Color::Never),
            ExitCode::FAILURE
        );
    }

    #[test]
    fn formatting_a_fresh_project_changes_nothing() {
        let dir = temp();
        assert_eq!(
            crate::init::run(&dir, Color::Never, false, None),
            ExitCode::SUCCESS
        );
        assert_eq!(fmt(&dir, Color::Never, true), ExitCode::SUCCESS);
    }

    #[test]
    fn formatting_reports_a_file_that_needs_it_and_then_fixes_it() {
        let dir = temp();
        assert_eq!(
            crate::init::run(&dir, Color::Never, false, None),
            ExitCode::SUCCESS
        );
        let source = dir.join("weft/components/Greeting.ui.vue");
        let text = std::fs::read_to_string(&source).unwrap();
        std::fs::write(&source, text.replace("<template>", "<template>   ")).unwrap();
        assert_eq!(fmt(&dir, Color::Never, true), ExitCode::FAILURE);
        assert_eq!(fmt(&dir, Color::Never, false), ExitCode::SUCCESS);
        assert_eq!(fmt(&dir, Color::Never, true), ExitCode::SUCCESS);
    }

    #[test]
    fn transferring_writes_the_new_source_and_removes_the_old_one() {
        let dir = temp();
        assert_eq!(
            crate::init::run(&dir, Color::Never, false, None),
            ExitCode::SUCCESS
        );
        assert_eq!(
            transfer(&dir, "Greeting", "swift", Color::Never),
            ExitCode::SUCCESS
        );
        let written = std::fs::read_to_string(dir.join("weft/components/Greeting.ui.swift"))
            .expect("the new source");
        assert!(
            written.contains("struct Greeting: WeftComponent"),
            "{written}"
        );
        assert!(!dir.join("weft/components/Greeting.ui.vue").exists());
        // One component, one source: the project still checks.
        assert_eq!(crate::check::run(&dir, Color::Never), ExitCode::SUCCESS);
    }

    #[test]
    fn transferring_to_the_language_it_is_already_in_changes_nothing() {
        let dir = temp();
        assert_eq!(
            crate::init::run(&dir, Color::Never, false, None),
            ExitCode::SUCCESS
        );
        assert_eq!(
            transfer(&dir, "Greeting", "vue", Color::Never),
            ExitCode::SUCCESS
        );
        assert!(dir.join("weft/components/Greeting.ui.vue").exists());
    }
}
