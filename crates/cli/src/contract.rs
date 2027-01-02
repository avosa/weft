//! `weft contract`: what a component promises, in the words the design is written in.
//!
//! One section per axis: how large it is, what it holds apart, what it paints with, the states it
//! draws differently, how long it moves for, what can be acted on, what it tells assistive
//! technology, and the widths it says anything different at. Tokens rather than numbers, because
//! a number is a value at one width on one device and a token is what the design decided.

use std::path::Path;
use std::process::ExitCode;

use diag::{Color, Report};

use crate::report;

/// What a component comes out as at every cell the project is held to, in the light: what it
/// wants at that width rather than the box it was placed in, because every root is placed in the
/// whole viewport and a box says nothing about the component. A size that never changes is a
/// component that draws the same at every width, said or not.
fn measure(open: &session::Session, component: &ir::Component) -> ir::Measured {
    let mut at = std::collections::BTreeMap::new();
    for cell in crate::compare::viewports(open) {
        let (scene, _) =
            crate::render::lay(open, component, cell.width, cell.height, ir::Theme::Light);
        let Some(root) = scene.root.as_ref() else {
            continue;
        };
        let wants = layout::intrinsic(
            root,
            layout::Room {
                width: Some(cell.width),
                height: None,
            },
            &layout::Blocks,
        );
        at.insert(
            cell.name.clone(),
            ir::ContractSize {
                width: wants.size.width,
                height: wants.size.height,
            },
        );
    }
    let steady = at
        .values()
        .all(|size| at.values().next().is_some_and(|first| first == size));
    ir::Measured { at, steady }
}

/// Write the contract for `name`, or for every component, to `out` or standard output. With
/// `measured`, each one is resolved and placed at every cell the project names, so the contract
/// says what the component does as well as what it promises.
pub fn run(
    root: &Path,
    color: Color,
    name: Option<&str>,
    measured: bool,
    out: Option<&Path>,
) -> ExitCode {
    let mut diagnostics = Report::new();
    let Some(mut open) = session::Session::open(root, &mut diagnostics) else {
        eprintln!("{}", diagnostics.render(color, false));
        return ExitCode::FAILURE;
    };
    open.refresh(&mut diagnostics);
    let chosen: Vec<&ir::Component> = open
        .components
        .iter()
        .filter(|c| name.is_none_or(|wanted| c.name == wanted))
        .collect();
    if chosen.is_empty() {
        let names: Vec<&str> = open.components.iter().map(|c| c.name.as_str()).collect();
        report::fail(
            &format!("no component is called `{}`", name.unwrap_or_default()),
            &format!("the project holds {}", names.join(", ")),
        );
        return ExitCode::FAILURE;
    }
    let mut contracts: Vec<ir::Contract> = Vec::with_capacity(chosen.len());
    for component in &chosen {
        let mut carried = pass::contract(component);
        if measured {
            carried.measured = Some(measure(&open, component));
        }
        contracts.push(carried);
    }
    let written = if name.is_some() {
        serde_json::to_string_pretty(&contracts[0])
    } else {
        serde_json::to_string_pretty(&contracts)
    }
    .unwrap_or_default();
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
