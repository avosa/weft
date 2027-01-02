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

/// One component resolved and placed at a width and an appearance, with every prop given a
/// stand-in: what it comes out as, without painting it.
pub fn lay(
    open: &session::Session,
    component: &ir::Component,
    width: f64,
    height: f64,
    theme: ir::Theme,
) -> (preview::Scene, layout::Laid) {
    let fixture = standing(component);
    drive(open, component, width, height, theme, &fixture, None)
}

/// One component resolved and placed with the values it was driven to, caught where a turn of its
/// own had reached: one moment of a component, which is what a state or a motion is checked at.
pub fn drive(
    open: &session::Session,
    component: &ir::Component,
    width: f64,
    height: f64,
    theme: ir::Theme,
    fixture: &preview::Fixture,
    moment: Option<f64>,
) -> (preview::Scene, layout::Laid) {
    let scene = preview::resolve(
        component,
        &preview::Against {
            tokens: &open.tokens,
            adapters: &open.adapters,
            siblings: &open.components,
            fixture,
            viewport: preview::Viewport::of(width, height, theme),
            moment,
        },
    );
    let laid = layout::solve(&scene, &layout::Blocks);
    (scene, laid)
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
    let (scene, laid) = lay(open, component, width, height, theme);
    let image = render::paint(&scene, &laid, &render::Blocks, 2.0);
    (scene, laid, image)
}

/// A stand-in value for every prop, so a component draws with something in it: the same values
/// the laboratory uses, with every question answered yes.
pub fn standing(component: &ir::Component) -> preview::Fixture {
    let mut fixture = preview::Fixture::new();
    for prop in &component.props {
        // What the component draws when a caller says nothing is what it was given a default
        // for, so the stand-in is that default where there is one. A thickness defaulting to
        // eight points drew one point tall against a made-up number, and every pin of a bar,
        // a dot and a ring was a picture of nothing.
        let given = prop.default.as_ref().and_then(written).unwrap_or_else(|| {
            // A number a component lays itself out by is a length, and a length of one point
            // draws nothing: a tile sized by its caller stood in at one pixel square and
            // pinned a picture of nothing. A number used anywhere else keeps its plain
            // stand-in, because a share of one is a share that is full.
            if matches!(prop.ty, ir::Type::Number) && lays_out_by(component, &prop.name) {
                preview::Given::Number(SIDE)
            } else {
                of(&prop.ty)
            }
        });
        fixture = fixture.with(prop.name.clone(), given);
    }
    fixture
}

/// The side a stand-in gives a length a caller would have decided: a mark's own size, which is
/// large enough to draw and small enough to sit in a row.
const SIDE: f64 = 24.0;

/// Whether the component lays itself out by this property: whether a width, a height or a side
/// of its padding is written from it.
fn lays_out_by(component: &ir::Component, name: &str) -> bool {
    let mut found = false;
    component.body.visit(&mut |node| {
        if let ir::Node::Element { element } = node {
            for attribute in &element.attributes {
                if !matches!(
                    attribute.name.as_str(),
                    "width" | "height" | "aspect" | "radius" | "corner-radius"
                ) && !attribute.name.starts_with("padding")
                {
                    continue;
                }
                for (_, value) in attribute.value.entries() {
                    // A width or a height written from a value is carried as that value rather
                    // than as a plain expression, so both shapes are read.
                    let expr = match value {
                        ir::Value::Expr { expr } => Some(expr),
                        ir::Value::Width {
                            width: ir::Width::Given { value } | ir::Width::GivenMax { value },
                        } => Some(value.as_ref()),
                        _ => None,
                    };
                    if let Some(expr) = expr {
                        expr.visit(&mut |held| {
                            if let ir::Expr::Ref { name: read, .. } = held
                                && read == name
                            {
                                found = true;
                            }
                        });
                    }
                }
            }
        }
    });
    found
}

/// A default written as a value rather than worked out, which is what a stand-in can use.
fn written(expr: &ir::Expr) -> Option<preview::Given> {
    match expr {
        // A default that names a token is that token: a number standing in for a text style
        // drew a component in whatever face the solver reaches for rather than the one written.
        ir::Expr::Token { token, .. } => Some(preview::Given::Token(token.clone())),
        ir::Expr::Number { value, .. } => Some(preview::Given::Number(*value)),
        ir::Expr::Int { value, .. } => Some(preview::Given::Whole(*value)),
        ir::Expr::Text { value, .. } => Some(preview::Given::Text(value.clone())),
        ir::Expr::Bool { value, .. } => Some(preview::Given::Bool(*value)),
        _ => None,
    }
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
