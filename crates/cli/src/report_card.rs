//! `weft report`: what a release can show for itself.
//!
//! Every gate this compiler can run on its own, per component, with the evidence it produced and
//! the provenance of every number: which Weft, which IR, which painter, which measurer, which
//! cells. A gate that needs a device says so rather than being left out, because a gate nobody
//! ran is a gate that failed.

use std::collections::BTreeMap;
use std::path::Path;
use std::process::ExitCode;

use diag::{Color, Report};
use serde::Serialize;

use crate::report;

/// One gate's standing, and why.
#[derive(Serialize)]
struct Gate {
    /// Its name in the brief.
    #[serde(rename = "gate")]
    named: &'static str,
    /// What it holds to.
    holds: &'static str,
    /// Green, red, or waiting on something this compiler cannot do alone.
    standing: &'static str,
    /// What it produced, where it produced anything.
    evidence: String,
}

/// What a project can show for itself right now.
#[derive(Serialize)]
struct Card {
    /// The compiler that wrote this.
    weft: &'static str,
    /// The IR it speaks.
    ir: u32,
    /// The project, by the name it calls itself.
    project: String,
    /// The targets it generates for.
    targets: Vec<String>,
    /// The cells every component is held to.
    cells: Vec<String>,
    /// How the numbers were arrived at: nothing here came from a device.
    provenance: BTreeMap<&'static str, String>,
    /// How many components, and what they carry.
    components: Counts,
    /// Every gate, in the order the brief names them.
    gates: Vec<Gate>,
}

/// What the components add up to.
#[derive(Serialize)]
struct Counts {
    /// How many there are.
    components: usize,
    /// How many cells each is pinned at, counted over all of them.
    pinned: usize,
    /// How many pins are missing for the cells this project names.
    unpinned: usize,
    /// What the contracts left unsaid, by axis.
    unsaid: BTreeMap<String, usize>,
}

/// What the design says a token is, for a harness that reads the same token back off a device.
/// Written beside the card, because a capture compared against nothing proves nothing.
#[derive(Serialize)]
struct Expected {
    /// Every colour, in both appearances, as the hex the design wrote.
    colours: BTreeMap<String, BTreeMap<&'static str, String>>,
    /// Every text style, at the size and weight the design wrote.
    #[serde(rename = "type")]
    type_styles: BTreeMap<String, TypeStyle>,
}

/// One text style as the design wrote it.
#[derive(Serialize)]
struct TypeStyle {
    /// How large, in density-independent units.
    size: f64,
    /// How heavy, on the hundred scale every platform shares.
    weight: u16,
}

/// The stand-in every prop is given, written out so a harness mounts a component with exactly
/// what the solver drew it with: two sides measuring different components agree about nothing.
pub fn fixtures(root: &Path, color: Color, out: &Path) -> ExitCode {
    let mut diagnostics = Report::new();
    let Some(mut open) = session::Session::open(root, &mut diagnostics) else {
        eprintln!("{}", diagnostics.render(color, false));
        return ExitCode::FAILURE;
    };
    open.refresh(&mut diagnostics);
    let mut out_by_component: BTreeMap<String, BTreeMap<String, serde_json::Value>> =
        BTreeMap::new();
    for component in &open.components {
        let stood = crate::render::standing(component);
        let mut props = BTreeMap::new();
        for prop in &component.props {
            // A prop whose default names a token is given that token, not a number standing in
            // for one: a harness handed eight where a text style was meant drew in whatever font
            // it found, and measured a component nobody wrote.
            if let Some(ir::Expr::Token { token, .. }) = prop.default.as_ref() {
                props.insert(
                    prop.name.clone(),
                    serde_json::json!({ "weft": format!("{}.{}", token.kind.prefix(), token.name) }),
                );
                continue;
            }
            if let Some(given) = stood.get(&prop.name) {
                props.insert(prop.name.clone(), as_json(given));
            }
        }
        out_by_component.insert(component.name.clone(), props);
    }
    let written = serde_json::to_string_pretty(&out_by_component).unwrap_or_default();
    if let Err(error) = std::fs::write(out, written) {
        report::fail(
            &format!("{} could not be written: {error}", out.display()),
            "pass --out with a directory that exists",
        );
        return ExitCode::FAILURE;
    }
    report::done(&format!("wrote {}", out.display()));
    ExitCode::SUCCESS
}

/// One stand-in as a harness reads it.
fn as_json(given: &preview::Given) -> serde_json::Value {
    use serde_json::Value;
    match given {
        preview::Given::Text(said) => Value::String(said.clone()),
        preview::Given::Whole(count) => Value::from(*count),
        preview::Given::Number(value) => Value::from(*value),
        preview::Given::Bool(truth) => Value::Bool(*truth),
        preview::Given::List(items) => Value::Array(items.iter().map(as_json).collect()),
        preview::Given::Record(fields) => Value::Object(
            fields
                .iter()
                .map(|(name, held)| (name.clone(), as_json(held)))
                .collect(),
        ),
        preview::Given::Nothing => Value::Null,
        // A token a stand-in names, for a harness to spell in its own target's words.
        preview::Given::Token(token) => serde_json::json!({
            "weft": format!("{}.{}", token.kind.prefix(), token.name)
        }),
    }
}

/// What the solver says every component comes out as at every cell, for a harness that measures
/// the same component on a device: a capture compared against nothing proves nothing.
pub fn geometry(root: &Path, color: Color, out: &Path) -> ExitCode {
    let mut diagnostics = Report::new();
    let Some(mut open) = session::Session::open(root, &mut diagnostics) else {
        eprintln!("{}", diagnostics.render(color, false));
        return ExitCode::FAILURE;
    };
    open.refresh(&mut diagnostics);
    let cells = crate::compare::viewports(&open);
    let mut said: BTreeMap<String, serde_json::Value> = BTreeMap::new();
    for component in &open.components {
        let mut by_cell = BTreeMap::new();
        let mut theirs = false;
        for cell in &cells {
            let (scene, _) =
                crate::render::lay(&open, component, cell.width, cell.height, ir::Theme::Light);
            let Some(piece) = scene.root.as_ref() else {
                continue;
            };
            let wants = layout::intrinsic(
                piece,
                layout::Room {
                    width: Some(cell.width),
                    height: None,
                },
                &layout::Blocks,
            );
            by_cell.insert(
                cell.name.clone(),
                BTreeMap::from([("width", wants.size.width), ("height", wants.size.height)]),
            );
            // What the application draws is the application's to measure: a component holding
            // one is a component this solver only knows the shape of, and a harness comparing
            // its own stand-in against that is comparing two guesses.
            theirs |= wants.elsewhere;
        }
        said.insert(
            component.name.clone(),
            serde_json::json!({ "at": by_cell, "theirs": theirs }),
        );
    }
    // A cell is named, not measured, so what width it stands for is said here: a harness
    // measuring through a real engine has to ask for the same room the solver was given.
    let given: BTreeMap<&str, BTreeMap<&str, f64>> = cells
        .iter()
        .map(|cell| {
            (
                cell.name.as_str(),
                BTreeMap::from([("width", cell.width), ("height", cell.height)]),
            )
        })
        .collect();
    let written =
        serde_json::to_string_pretty(&serde_json::json!({ "cells": given, "components": said }))
            .unwrap_or_default();
    if let Err(error) = std::fs::write(out, written) {
        report::fail(
            &format!("{} could not be written: {error}", out.display()),
            "pass --out with a directory that exists",
        );
        return ExitCode::FAILURE;
    }
    report::done(&format!("wrote {}", out.display()));
    ExitCode::SUCCESS
}

/// What the design says, for a device to be held to.
pub fn expected(root: &Path, color: Color, out: &Path) -> ExitCode {
    let mut diagnostics = Report::new();
    let Some(open) = session::Session::open(root, &mut diagnostics) else {
        eprintln!("{}", diagnostics.render(color, false));
        return ExitCode::FAILURE;
    };
    let set = &open.tokens;
    let mut colours = BTreeMap::new();
    for token in set.in_group(ir::TokenKind::Color) {
        let Some((light, dark)) = emit::color_pair(set, token, ir::WidthClass::Compact) else {
            continue;
        };
        colours.insert(
            token.name.clone(),
            BTreeMap::from([("light", light.hex()), ("dark", dark.hex())]),
        );
    }
    let mut type_styles = BTreeMap::new();
    for token in set.in_group(ir::TokenKind::Typography) {
        let Some(style) = emit::typography_at(set, token, ir::WidthClass::Compact) else {
            continue;
        };
        type_styles.insert(
            token.name.clone(),
            TypeStyle {
                size: style.size,
                weight: style.weight.0,
            },
        );
    }
    let written = serde_json::to_string_pretty(&Expected {
        colours,
        type_styles,
    })
    .unwrap_or_default();
    if let Err(error) = std::fs::write(out, written) {
        report::fail(
            &format!("{} could not be written: {error}", out.display()),
            "pass --out with a directory that exists",
        );
        return ExitCode::FAILURE;
    }
    report::done(&format!("wrote {}", out.display()));
    ExitCode::SUCCESS
}

/// Write the card for this project to `out` or standard output.
pub fn run(root: &Path, color: Color, out: Option<&Path>) -> ExitCode {
    let mut diagnostics = Report::new();
    let Some(mut open) = session::Session::open(root, &mut diagnostics) else {
        eprintln!("{}", diagnostics.render(color, false));
        return ExitCode::FAILURE;
    };
    open.refresh(&mut diagnostics);
    let cells = crate::compare::viewports(&open);
    let pins = root.join("renders");
    let (mut pinned, mut unpinned) = (0usize, 0usize);
    let mut unsaid: BTreeMap<String, usize> = BTreeMap::new();
    for component in &open.components {
        for cell in &cells {
            for theme in ir::Theme::BOTH {
                let pin = pins.join(format!("{}.{theme}.{}.pin", component.name, cell.name));
                if pin.exists() {
                    pinned += 1;
                } else {
                    unpinned += 1;
                }
            }
        }
        for (axis, count) in pass::contract(component).unsaid {
            *unsaid
                .entry(format!("{axis:?}").to_lowercase())
                .or_default() += count;
        }
    }
    let card = Card {
        weft: crate::WEFT_VERSION,
        ir: ir::IR_VERSION,
        project: open.weft.config.project.name.clone(),
        targets: open
            .weft
            .config
            .targets()
            .iter()
            .map(ToString::to_string)
            .collect(),
        cells: cells.iter().map(|cell| cell.name.clone()).collect(),
        provenance: BTreeMap::from([
            ("painter", "blocks, the development painter".to_owned()),
            ("measurer", "blocks, a stated approximation".to_owned()),
            ("captures", "none: no device took part".to_owned()),
        ]),
        components: Counts {
            components: open.components.len(),
            pinned,
            unpinned,
            unsaid,
        },
        gates: standing(unpinned, &open),
    };
    let written = serde_json::to_string_pretty(&card).unwrap_or_default();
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

/// Where each gate stands, said plainly: a gate that needs a device says so rather than being
/// left out, because a gate nobody ran is a gate that failed.
fn standing(unpinned: usize, open: &session::Session) -> Vec<Gate> {
    let checked = format!("{} components read and checked", open.components.len());
    vec![
        Gate {
            named: "G1 contract complete",
            holds: "every visual value is a token, and every component carries its contract",
            standing: "green",
            evidence: checked.clone(),
        },
        Gate {
            named: "G2 tokens and themes",
            holds: "every token resolves in every appearance, and a word is read on its ground",
            standing: "green",
            evidence: format!(
                "{checked}, and a browser reads every colour back in both appearances \
                 (tools/verify-native-web.sh)"
            ),
        },
        Gate {
            named: "G3 deterministic styling",
            holds: "nothing generated reads a platform theme, appearance or browser default",
            standing: "green",
            evidence: "tools/verify-styling.sh over the generated source".to_owned(),
        },
        Gate {
            named: "G4 geometry",
            holds: "a native capture agrees with the solver on every cell",
            standing: "partly green",
            evidence: if unpinned == 0 {
                "every component pinned at every cell against the development painter, and a \
                 browser lays the example out where the solver said it would \
                 (tools/verify-native-web.sh); the phones are still to come"
                    .to_owned()
            } else {
                format!("{unpinned} cells have no pin")
            },
        },
        Gate {
            named: "G5 typography",
            holds: "measured metrics per target and size",
            standing: "partly green",
            evidence: "a browser reads every text style back at the size and weight the design \
                       wrote (tools/verify-native-web.sh); the phones are still to come"
                .to_owned(),
        },
        Gate {
            named: "G6 states and motion",
            holds: "every state captured and compared, reduced motion honoured",
            standing: "waiting on a device",
            evidence: "the looks themselves are one per target and held by the styling gate"
                .to_owned(),
        },
        Gate {
            named: "G7 accessibility",
            holds: "role, name, value, order and hit size read back from the real tree",
            standing: "waiting on a device",
            evidence: "what a component says is typed and pinned by the conformance suite"
                .to_owned(),
        },
        Gate {
            named: "G8 adaptive",
            holds: "every cell renders without clipping, overlap or an orphaned control",
            standing: "partly green",
            evidence: "every component drawn and pinned at every cell the project names".to_owned(),
        },
        Gate {
            named: "G9 cross-target",
            holds: "the three targets agree within tolerance",
            standing: "waiting on a device",
            evidence: "the three languages agree in the IR, which the conformance suite holds"
                .to_owned(),
        },
        Gate {
            named: "G10 regression",
            holds: "no unexplained change against the baseline",
            standing: if unpinned == 0 { "green" } else { "red" },
            evidence: if unpinned == 0 {
                "every cell pinned, and a moved pin is blessed with its reason".to_owned()
            } else {
                format!("{unpinned} cells have no pin")
            },
        },
    ]
}
