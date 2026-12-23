//! `weft doctor`: read the real project files and report every mismatch, before a build does.

use std::path::Path;
use std::process::ExitCode;

use weft_config::{Pin, Tool};
use weft_diag::{Color, Report};

use crate::report;

/// Check the project rooted at or above `root`.
pub fn run(root: &Path, color: Color) -> ExitCode {
    let mut diagnostics = Report::new();
    let Some(project) = weft_config::load(root, &mut diagnostics) else {
        report::print(&diagnostics, color);
        return ExitCode::FAILURE;
    };

    let resolved = weft_config::resolve_auto(&project);
    report::done(&format!(
        "weft {} in {}",
        crate::WEFT_VERSION,
        project.root.display()
    ));
    report::done(&format!(
        "reference platform {}, generating for {}",
        project.config.design.reference,
        project
            .config
            .platforms()
            .map(|p| p.as_str().to_owned())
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

    let failed = report::print(&diagnostics, color);
    if failed {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}

fn pin_of(targets: &weft_config::Targets, tool: Tool) -> Pin {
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
