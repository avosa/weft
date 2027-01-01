//! `weft render`: one component, drawn by the development solver and painter, with the findings
//! the audits make about it. The image is the painter's approximation and says so; what a phone
//! would put on the screen is a platform harness's answer, never this one's.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use diag::{Color, Report};

use crate::report;

/// Draw `name` at `width` by `height` in `theme`, write the image, and print the findings.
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
    let (scene, laid, image) = draw(&open, component, width, height, theme);
    let path: PathBuf = out.map_or_else(
        || root.join(format!("{name}.{theme}.{width:.0}.png")),
        Path::to_path_buf,
    );
    if let Err(error) = std::fs::write(&path, render::to_png(&image)) {
        report::fail(
            &format!("{} could not be written: {error}", path.display()),
            "pass --out with a directory that exists",
        );
        return ExitCode::FAILURE;
    }
    report::done(&format!(
        "wrote {} ({}x{} at 2x, the development painter: blocks where words go, not a phone's pixels)",
        path.display(),
        image.width,
        image.height
    ));
    let looked = verify::look(
        scene,
        laid,
        verify::Provenance::synthetic("blocks", Some("blocks".to_owned())),
    );
    if looked.report.findings.is_empty() {
        report::done("nothing found");
    }
    for finding in &looked.report.findings {
        let measured = finding
            .measured
            .as_ref()
            .map(|m| format!(" [{:.2} {}]", m.found, m.units))
            .unwrap_or_default();
        println!(
            "{:9} {:10} {}{measured}",
            format!("{:?}", finding.weight).to_lowercase(),
            finding.kind,
            finding.said
        );
    }
    ExitCode::SUCCESS
}

/// One component resolved, placed and painted at a width and an appearance, by the development
/// solver and painter, with every prop given a stand-in.
pub fn draw(
    open: &session::Session,
    component: &ir::Component,
    width: f64,
    height: f64,
    theme: ir::Theme,
) -> (preview::Scene, layout::Laid, render::Image) {
    let fixture = standing(component);
    let scene = preview::resolve(
        component,
        &preview::Against {
            tokens: &open.tokens,
            adapters: &open.adapters,
            siblings: &open.components,
            fixture: &fixture,
            viewport: preview::Viewport::of(width, height, theme),
        },
    );
    let laid = layout::solve(&scene, &layout::Blocks);
    let image = render::paint(&scene, &laid, &render::Blocks, 2.0);
    (scene, laid, image)
}

/// A stand-in value for every prop, so a component draws with something in it: the same values
/// the laboratory uses, with every question answered yes.
fn standing(component: &ir::Component) -> preview::Fixture {
    let mut fixture = preview::Fixture::new();
    for prop in &component.props {
        fixture = fixture.with(prop.name.clone(), of(&prop.ty));
    }
    fixture
}

fn of(ty: &ir::Type) -> preview::Given {
    match ty {
        ir::Type::Text => preview::Given::Text("Weft".to_owned()),
        ir::Type::Int => preview::Given::Whole(3),
        ir::Type::Number => preview::Given::Number(1.0),
        ir::Type::Bool => preview::Given::Bool(true),
        ir::Type::Enum { cases } => {
            preview::Given::Text(cases.first().cloned().unwrap_or_default())
        }
        ir::Type::List { of: held } => preview::Given::List(vec![of(held)]),
        ir::Type::Optional { of: held } => of(held),
        ir::Type::Token { .. } => preview::Given::Number(8.0),
        ir::Type::Model { .. } | ir::Type::Callback { .. } => preview::Given::Nothing,
    }
}
