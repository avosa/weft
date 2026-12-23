//! `weft doctor`: read the real project files and report every mismatch, before a build does.

use std::path::Path;
use std::process::ExitCode;

use config::{Pin, Tool};
use diag::{Color, Report};
use ir::WidthClass;
use tokens::{Layer, TokenSet};

use crate::report;

/// Check the project rooted at or above `root`.
pub fn run(root: &Path, color: Color) -> ExitCode {
    let mut diagnostics = Report::new();
    let Some(project) = config::load(root, &mut diagnostics) else {
        report::print(&diagnostics, color);
        return ExitCode::FAILURE;
    };

    let resolved = config::resolve_auto(&project);
    report::done(&format!(
        "weft {} in {}",
        crate::WEFT_VERSION,
        project.root.display()
    ));
    report::done(&format!(
        "reference {}, generating for {}",
        project.config.design.reference,
        project
            .config
            .targets()
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join(", ")
    ));

    for tool in Tool::ALL {
        let found = resolved.iter().find(|(t, _)| *t == tool).map(|(_, v)| v);
        let pin = pin_of(&project.config.targets, tool);
        let state = match (found, pin.is_auto()) {
            (Some(version), true) => format!("{version} (detected)"),
            (Some(version), false) => version.to_string(),
            (None, true) => "not found in this project".to_owned(),
            (None, false) => "unset".to_owned(),
        };
        report::done(&format!("  {:<16} {state}", tool.key()));
    }

    report_tokens(&project, &mut diagnostics);
    report_binary(&project);

    let failed = report::print(&diagnostics, color);
    if failed {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}

/// Say which Weft the project pins, and whether the binary running is that one.
///
/// A build plugin runs the project-local binary, so a laptop running a different one by hand is
/// the kind of difference that shows up as an unexplained diff later.
fn report_binary(project: &config::Project) {
    let Some(lock) = project.lock.as_ref() else {
        report::done(&format!(
            "  {:<16} no weft.lock; run `weft upgrade --write` to pin this release",
            "pinned weft"
        ));
        return;
    };
    let state = if lock.weft == crate::WEFT_VERSION {
        format!("{} (this binary)", lock.weft)
    } else {
        format!(
            "{}, and this binary is {}; run `sh tools/weft-sync`",
            lock.weft,
            crate::WEFT_VERSION
        )
    };
    report::done(&format!("  {:<16} {state}", "pinned weft"));

    let local = project.path(".local/weft/current/bin/weft");
    if local.exists() {
        report::done(&format!("  {:<16} {}", "installed at", local.display()));
    }
    if !lock.binaries.is_empty() {
        let triples: Vec<&str> = lock.binaries.keys().map(String::as_str).collect();
        report::done(&format!(
            "  {:<16} {}",
            "digests pinned",
            triples.join(", ")
        ));
    }
}

/// Read the project's tokens and say how many there are, in both appearances.
fn report_tokens(project: &config::Project, diagnostics: &mut Report) {
    let layers: Vec<Layer> = project
        .config
        .design
        .token_layers(&project.root)
        .into_iter()
        .map(|(file, theme, width)| Layer { file, theme, width })
        .collect();
    let base = layers.first().map(|l| l.file.clone()).unwrap_or_default();
    let (tokens, problems) = TokenSet::load(&layers);
    diagnostics.extend(problems);
    for layer in &layers {
        diagnostics.add_source(diag::SourceFile::new(
            &layer.file,
            std::fs::read_to_string(&layer.file).unwrap_or_default(),
        ));
    }
    report::done(&format!(
        "  {:<16} {} tokens across {} layer{}",
        "tokens",
        tokens.len(),
        layers.len(),
        if layers.len() == 1 { "" } else { "s" }
    ));
    for kind in ir::TokenKind::ALL {
        let count = tokens.in_group(kind).count();
        if count > 0 {
            report::done(&format!("    {:<14} {count}", kind.prefix()));
        }
    }
    // A width class with nothing of its own still draws, so report what is actually declared.
    let widened: Vec<String> = WidthClass::ALL
        .into_iter()
        .filter(|class| {
            tokens
                .iter()
                .any(|(_, responsive)| responsive.classes().any(|c| c == *class))
        })
        .map(|class| class.to_string())
        .collect();
    if !widened.is_empty() {
        report::done(&format!("    {:<14} {}", "widths", widened.join(", ")));
    }
    let both = tokens
        .iter()
        .filter(|(_, responsive)| responsive.entries().any(|(_, themed)| !themed.is_uniform()))
        .count();
    report::done(&format!(
        "    {:<14} {both} of {} differ in dark",
        "themes",
        tokens.len()
    ));
    diagnostics.extend(tokens.report_missing_dark_forms(&base));
}

fn pin_of(targets: &config::Targets, tool: Tool) -> Pin {
    match tool {
        Tool::Swift => targets.swift.clone(),
        Tool::Kotlin => targets.kotlin.clone(),
        Tool::ComposeBom => targets.compose_bom.clone(),
        Tool::Vue => targets.vue.clone(),
        Tool::TypeScript => targets.typescript.clone(),
        Tool::Vite => targets.vite.clone(),
        Tool::IosMin => Pin::Fixed(targets.ios_min.clone()),
        Tool::AndroidMinSdk => Pin::Fixed(targets.android_min_sdk.clone()),
    }
}
