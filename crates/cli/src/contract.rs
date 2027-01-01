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

/// Write the contract for `name`, or for every component, to `out` or standard output.
pub fn run(root: &Path, color: Color, name: Option<&str>, out: Option<&Path>) -> ExitCode {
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
    let contracts: Vec<ir::Contract> = chosen.into_iter().map(pass::contract).collect();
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
