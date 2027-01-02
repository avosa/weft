//! `weft simulate`: a component driven through the moments it has, and what it says at each one.
//!
//! A component is not one picture. It is a piece of state at either value, a turn caught at four
//! points of its cycle and the same component held still for a reader who asked for less
//! movement. Each of those is resolved and placed like any other scene, and what it tells
//! assistive technology is read back from it: what each control is called, what it is, what it
//! reads as, and how large a finger has to be to hit it.
//!
//! What this drives is the development solver, which is where a fault is cheapest to find. The
//! same moments read back from each platform's own accessibility tree are the harnesses' work.

use std::collections::BTreeMap;
use std::path::Path;
use std::process::ExitCode;

use diag::{Color, Report};
use preview::scene::{Piece, PieceKind};

use crate::report;

/// The least a finger reliably hits, in the units a design is drawn in. iOS asks for 44, Android
/// for 48 at its own density and the web for 44: the smallest of the three is the one that holds
/// everywhere, and a control under it is a control somebody misses.
const REACH: f64 = 44.0;

/// Where in a turn a component is caught, as shares of one cycle. Four points and the component
/// held still: a sweep that reads right at the start and wrong at the half is wrong.
const MOMENTS: [f64; 4] = [0.0, 0.25, 0.5, 0.75];

/// One moment of one component: what drove it, and what it said.
#[derive(serde::Serialize)]
struct Moment {
    /// What the moment is called, which is what a finding names.
    called: String,
    /// What each control of it tells assistive technology, in the order they are drawn.
    says: Vec<Said>,
}

/// What one piece tells assistive technology, and how large it ended up.
#[derive(serde::Serialize)]
struct Said {
    /// Which piece, by the identity the scene gave it.
    id: String,
    /// What it is called.
    #[serde(skip_serializing_if = "Option::is_none")]
    label: Option<String>,
    /// What it is, where it says.
    #[serde(skip_serializing_if = "Option::is_none")]
    role: Option<String>,
    /// What it reads as, where it says.
    #[serde(skip_serializing_if = "Option::is_none")]
    value: Option<String>,
    /// How wide it came out.
    width: f64,
    /// How tall it came out.
    height: f64,
}

/// Drive every component of the project, or the one named, and say what each moment tells
/// assistive technology. With `check`, a control nobody can name or nobody can hit is a failure.
pub fn run(
    root: &Path,
    color: Color,
    name: Option<&str>,
    check: bool,
    out: Option<&Path>,
) -> ExitCode {
    let mut diagnostics = Report::new();
    let Some(mut open) = session::Session::open(root, &mut diagnostics) else {
        eprintln!("{}", diagnostics.render(color, false));
        return ExitCode::FAILURE;
    };
    open.refresh(&mut diagnostics);
    if let Some(name) = name
        && !open.components.iter().any(|one| one.name == name)
    {
        let names: Vec<&str> = open
            .components
            .iter()
            .map(|one| one.name.as_str())
            .collect();
        report::fail(
            &format!("no component is called `{name}`"),
            &format!("the project holds {}", names.join(", ")),
        );
        return ExitCode::FAILURE;
    }
    let cells = crate::compare::viewports(&open);
    let allowed = allowed(root);
    let mut said: BTreeMap<String, Vec<Moment>> = BTreeMap::new();
    let mut findings: Vec<String> = Vec::new();
    let mut moments = 0usize;
    for component in &open.components {
        if name.is_some_and(|name| name != component.name) {
            continue;
        }
        let cell = &cells[0];
        let mut held = Vec::new();
        for (called, driven, moment) in drives(component) {
            let (scene, laid) = crate::render::drive(
                &open,
                component,
                cell.width,
                cell.height,
                ir::Theme::Light,
                &driven,
                moment,
            );
            let Some(root) = scene.root.as_ref() else {
                continue;
            };
            let mut says = Vec::new();
            for piece in root.walk() {
                if !speaks(piece) {
                    continue;
                }
                let placed = laid.places.get(&piece.id);
                let (width, height) =
                    placed.map_or((0.0, 0.0), |placed| (placed.at.width, placed.at.height));
                // A control holding something the application draws is as large as the
                // application draws it, which this does not know and will not guess at.
                let theirs = placed.is_some_and(|placed| placed.elsewhere);
                if check && !theirs && !excused(&allowed, &component.name, &piece.id.0) {
                    name_it(component, &called, piece, &mut findings);
                    reach_it(component, &called, piece, width, height, &mut findings);
                }
                says.push(Said {
                    id: piece.id.0.clone(),
                    label: piece.says.label.clone(),
                    role: piece.says.role.clone(),
                    value: piece.says.value.clone(),
                    width,
                    height,
                });
            }
            moments += 1;
            held.push(Moment { called, says });
        }
        said.insert(component.name.clone(), held);
    }
    for finding in &findings {
        eprintln!("simulate: {finding}");
    }
    if let Some(path) = out {
        let written = serde_json::to_string_pretty(&said).unwrap_or_default();
        if let Err(error) = std::fs::write(path, written) {
            report::fail(
                &format!("{} could not be written: {error}", path.display()),
                "pass --out with a directory that exists",
            );
            return ExitCode::FAILURE;
        }
        report::done(&format!("wrote {}", path.display()));
    }
    if !findings.is_empty() {
        report::fail(
            &format!(
                "{} of {moments} moments said something nobody can act on",
                findings.len()
            ),
            "give the control a name, or make it large enough to hit",
        );
        return ExitCode::FAILURE;
    }
    report::done(&format!(
        "{moments} moments of {} components, every control named and within reach",
        said.len()
    ));
    ExitCode::SUCCESS
}

/// What a project has looked at and decided is right as it is: one line per control, as
/// `<component> <piece|*> <why>`, in `simulate.allow` beside the project's own config. A control
/// named here is a control somebody answered for, which is not the same as one nobody checked.
fn allowed(root: &Path) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    let Ok(text) = std::fs::read_to_string(root.join("simulate.allow")) else {
        return out;
    };
    for line in text.lines() {
        let said = line.trim();
        if said.is_empty() || said.starts_with('#') {
            continue;
        }
        let mut parts = said.split_whitespace();
        let (Some(component), Some(piece)) = (parts.next(), parts.next()) else {
            continue;
        };
        out.insert(
            format!("{component} {piece}"),
            parts.collect::<Vec<&str>>().join(" "),
        );
    }
    out
}

/// Whether this control is one the project answered for.
fn excused(allowed: &BTreeMap<String, String>, component: &str, piece: &str) -> bool {
    allowed.contains_key(&format!("{component} {piece}"))
        || allowed.contains_key(&format!("{component} *"))
        || allowed.contains_key("* *")
}

/// A control with nothing to call it is a control a reader is told nothing about.
fn name_it(component: &ir::Component, called: &str, piece: &Piece, findings: &mut Vec<String>) {
    if piece.says.hidden || piece.says.label.is_some() || says_itself(piece) {
        return;
    }
    findings.push(format!(
        "{} at {called}: the control `{}` has nothing to call it",
        component.name, piece.id.0
    ));
}

/// A control smaller than a finger is a control somebody misses.
fn reach_it(
    component: &ir::Component,
    called: &str,
    piece: &Piece,
    width: f64,
    height: f64,
    findings: &mut Vec<String>,
) {
    if piece.says.hidden || width <= 0.0 || height <= 0.0 {
        return;
    }
    if width + 0.5 < REACH || height + 0.5 < REACH {
        findings.push(format!(
            "{} at {called}: the control `{}` is {width:.0} by {height:.0}, and a finger needs \
             {REACH:.0} each way",
            component.name, piece.id.0
        ));
    }
}

/// Whether a piece is one assistive technology is told about at all.
fn speaks(piece: &Piece) -> bool {
    matches!(piece.kind, PieceKind::Control)
}

/// Whether a control carries its own name: a word inside it is what a reader is told.
fn says_itself(piece: &Piece) -> bool {
    piece
        .walk()
        .any(|held| matches!(&held.kind, PieceKind::Words { said } if !said.trim().is_empty()))
}

/// Every moment a component has: held still, each point of a turn where it turns at all, and each
/// piece of its own state at the other value.
///
/// One piece of state moves at a time. Every combination of every piece is a number that doubles
/// with each one, and a component drawing differently for two at once is a component saying so in
/// a derived value, which moves with them.
fn drives(component: &ir::Component) -> Vec<(String, preview::Fixture, Option<f64>)> {
    let standing = crate::render::standing(component);
    let mut out = vec![("at rest".to_owned(), standing.clone(), None)];
    if turns(component) {
        for moment in MOMENTS {
            out.push((
                format!("{:.0}% through a turn", moment * 100.0),
                standing.clone(),
                Some(moment),
            ));
        }
    }
    for state in &component.state {
        if !matches!(state.ty, ir::Type::Bool) {
            continue;
        }
        let was = matches!(state.initial, ir::Expr::Bool { value: true, .. });
        out.push((
            format!("`{}` {}", state.name, if was { "off" } else { "on" }),
            standing
                .clone()
                .with(state.name.clone(), preview::Given::Bool(!was)),
            None,
        ));
    }
    out
}

/// Whether anything in the component moves at all.
fn turns(component: &ir::Component) -> bool {
    component
        .state
        .iter()
        .any(|state| matches!(state.initial, ir::Expr::Turn { .. }))
}
