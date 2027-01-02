//! Look at every component of a project, and say what was found.
//!
//! The first thing the verification engine is pointed at is the source it was built for. One
//! compiler reads the components; the preview resolves each with whatever values it is given; the
//! solver places them; the audits say what is wrong and what could not be reached.

use std::path::Path;

fn main() {
    let root = std::env::args().nth(1).unwrap_or_else(|| ".".to_owned());
    let mut report = diag::Report::new();
    let Some(mut open) = session::Session::open(Path::new(&root), &mut report) else {
        eprintln!("{}", report.render(diag::Color::Never, false));
        std::process::exit(1);
    };
    open.refresh(&mut report);
    let read = &open;
    let mut findings = 0usize;
    let mut looked = 0usize;
    let mut said: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();
    for component in &read.components {
        // Both ways round every question the component asks, because a branch nothing answers is
        // a branch nobody looks at: a component drawn with no values resolves to nothing at all.
        for answer in [true, false] {
            let fixture = standing(component, answer);
            let scene = preview::resolve(
                component,
                &preview::Against {
                    tokens: &read.tokens,
                    adapters: &read.adapters,
                    siblings: &read.components,
                    fixture: &fixture,
                    viewport: preview::Viewport::of(390.0, 844.0, ir::Theme::Light),
                    moment: None,
                },
            );
            let laid = layout::solve(&scene, &layout::Blocks);
            let found = verify::look(
                scene,
                laid,
                verify::Provenance::synthetic("blocks", Some("blocks".to_owned())),
            );
            looked += 1;
            for finding in &found.report.findings {
                findings += 1;
                let measured = finding
                    .measured
                    .as_ref()
                    .map(|m| format!(" [{:.2} {}]", m.found, m.units))
                    .unwrap_or_default();
                let line = format!(
                    "{:9} {:24} {:10} {}{measured}",
                    format!("{:?}", finding.weight).to_lowercase(),
                    component.name,
                    finding.kind,
                    finding.said
                );
                // The same fault found down both branches is one fault.
                if said.insert(line.clone()) {
                    findings += 1;
                    println!("{line}");
                }
            }
        }
    }
    println!("\nlooked at {looked} arrangements, found {findings}");
}

/// Values for one component: whatever it declared, answered plainly.
///
/// Nothing here is meant to look like real content. It is meant to make every branch of the
/// component resolve, so the audits see the arrangement rather than an empty scene.
fn standing(component: &ir::Component, answer: bool) -> preview::Fixture {
    let mut fixture = preview::Fixture::new();
    for prop in &component.props {
        fixture = fixture.with(prop.name.clone(), of(&prop.ty, answer));
    }
    fixture
}

/// One stand-in value of a declared type.
fn of(ty: &ir::Type, answer: bool) -> preview::Given {
    match ty {
        ir::Type::Text => preview::Given::Text("Weft".to_owned()),
        ir::Type::Int => preview::Given::Whole(3),
        ir::Type::Number => preview::Given::Number(1.0),
        ir::Type::Bool => preview::Given::Bool(answer),
        ir::Type::Enum { cases } => {
            preview::Given::Text(cases.first().cloned().unwrap_or_default())
        }
        ir::Type::List { of: held } => preview::Given::List(vec![of(held, answer)]),
        ir::Type::Optional { of: held } => {
            if answer {
                of(held, answer)
            } else {
                preview::Given::Nothing
            }
        }
        ir::Type::Token { .. } => preview::Given::Number(8.0),
        ir::Type::Model { .. } | ir::Type::Callback { .. } => preview::Given::Nothing,
    }
}
