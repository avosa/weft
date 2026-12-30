//! Looking at a component, and saying what was found and how.
//!
//! This is the orchestration every surface shares. The command line, the language server, an
//! editor and an agent all ask the same question here and get the same answer, because there is
//! one of everything: one compiler, one preview, one solver, one set of audits.
//!
//! Two rules shape everything in this crate. Nothing is claimed without the evidence beside it —
//! every report carries what measured it, what drew it, and what it could not reach. And skipped
//! is never passed: a target that could not run, a value nothing was given for and a node the
//! model does not cover are all said out loud, in the same report as the findings.

pub mod audit;
pub mod finding;

pub use audit::{audit, contrast, elsewhere};
pub use finding::{Finding, Measured, Provenance, Report, Uncovered, Weight};

use layout::Laid;
use preview::Scene;

/// What one look at a component produced: the scene, where everything ended up, and the report.
///
/// All three are kept, because each surface wants a different one. A person wants the report; an
/// editor wants the geometry to draw over an outline; a comparison wants the scene.
#[derive(Clone, Debug)]
pub struct Looked {
    /// What the component resolved to.
    pub scene: Scene,
    /// Where everything ended up.
    pub laid: Laid,
    /// What was found, and how.
    pub report: Report,
}

/// Look at one resolved scene: lay it out, run every audit, and say what was found.
///
/// The provenance comes in rather than being invented here: this crate does not know whether the
/// geometry it was handed came from its own solver or from a platform, and a report that guessed
/// would be a report that lies about which it is.
#[must_use]
pub fn look(scene: Scene, laid: Laid, provenance: Provenance) -> Looked {
    let (findings, mut uncovered) = audit(&scene, &laid);
    uncovered.extend(elsewhere(&scene));
    let mut report = Report {
        component: scene.component.clone(),
        viewport: scene.viewport,
        provenance,
        findings,
        uncovered,
        pieces: scene.pieces().count(),
    };
    report.settle();
    Looked {
        scene,
        laid,
        report,
    }
}
