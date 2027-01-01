//! `weft inspect`: one component as the development preview resolves and places it, written as
//! JSON for an editor, an agent or a person to read: every piece with its identity, what it is
//! drawn in, what it tells assistive technology, and where it ended up.

use std::path::Path;
use std::process::ExitCode;

use diag::{Color, Report};

use crate::report;

/// Resolve and place `name` at `width` by `height` in `theme`, and write the scene and its
/// geometry as JSON to `out` or standard output.
pub fn run(
    root: &Path,
    color: Color,
    name: &str,
    width: f64,
    height: f64,
    theme: &str,
    out: Option<&Path>,
) -> ExitCode {
    let theme: ir::Theme = match theme.parse() {
        Ok(theme) => theme,
        Err(error) => {
            report::fail(
                &error.to_string(),
                "pass light, dark, light-contrast or dark-contrast",
            );
            return ExitCode::FAILURE;
        }
    };
    let mut diagnostics = Report::new();
    let Some(mut open) = session::Session::open(root, &mut diagnostics) else {
        eprintln!("{}", diagnostics.render(color, false));
        return ExitCode::FAILURE;
    };
    open.refresh(&mut diagnostics);
    let Some(component) = open.components.iter().find(|c| c.name == name) else {
        let names: Vec<&str> = open.components.iter().map(|c| c.name.as_str()).collect();
        report::fail(
            &format!("no component is called `{name}`"),
            &format!("the project holds {}", names.join(", ")),
        );
        return ExitCode::FAILURE;
    };
    let (scene, laid, _) = crate::render::draw(&open, component, width, height, theme);
    let text = serde_json::json!({
        "component": name,
        "viewport": { "width": width, "height": height, "theme": theme.as_str() },
        "renderer": "blocks",
        "scene": scene,
        "laid": laid,
    });
    let written = serde_json::to_string_pretty(&text).unwrap_or_default();
    match out {
        Some(path) => {
            if let Err(error) = std::fs::write(path, written) {
                report::fail(
                    &format!("{} could not be written: {error}", path.display()),
                    "pass --out with a directory that exists",
                );
                return ExitCode::FAILURE;
            }
            report::done(&format!("wrote {}", path.display()));
        }
        None => println!("{written}"),
    }
    ExitCode::SUCCESS
}
