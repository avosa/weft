//! What a verification says it found, and what it says about how it found it.
//!
//! Every finding carries where it is, what measured it and what was not covered. A report that
//! said only "nine problems" would be a report nobody could act on and nobody could check: the
//! shape here exists so that "no claim without evidence" is a thing the type system helps with
//! rather than a thing somebody remembers.

use serde::{Deserialize, Serialize};

/// How much a finding matters.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Weight {
    /// Something a person will hit: a control that cannot be reached, words off the screen.
    Broken,
    /// Something that reads wrong without being unusable.
    Off,
    /// Something worth knowing that may be deliberate.
    Noted,
}

/// One thing a verification found.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Finding {
    /// What kind of thing it is, in one word, so a report can be grouped and a fix can be looked
    /// up: `overflow`, `unreachable`, `contrast`, `drift`.
    pub kind: String,
    /// How much it matters.
    pub weight: Weight,
    /// Which piece of the scene, by the name the scene gave it.
    pub piece: preview::PieceId,
    /// What is wrong, in a sentence somebody can act on.
    pub said: String,
    /// Where in the source it came from, so a finding points at something a person can open.
    pub at: diag::Span,
    /// The numbers behind it, where there are any: what was measured and what was expected.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub measured: Option<Measured>,
}

/// What a finding measured, and against what.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Measured {
    /// What was found.
    pub found: f64,
    /// What was expected, where anything was.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wanted: Option<f64>,
    /// How far apart the two may be before it is a finding at all.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tolerance: Option<f64>,
    /// What the numbers are in: points, pixels, a share, a ratio.
    pub units: String,
}

/// Something a verification could not look at, and why.
///
/// Skipped is not passed. A run that could not reach a target, could not resolve a value or met a
/// node it does not model says so here, and every report carries the list.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Uncovered {
    /// What was not looked at.
    pub what: String,
    /// Why not, in a sentence.
    pub why: String,
}

/// Where a report's numbers came from.
///
/// Carried on every report, because an approximate width and a native one are not the same claim
/// and a reader has to be able to tell which they are holding.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Provenance {
    /// What measured the words.
    pub measurer: String,
    /// What drew the pixels, where any were drawn.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub painter: Option<String>,
    /// Which target this is about, where it is about one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target: Option<String>,
    /// What the harness was built against, where a platform was involved at all.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub toolchain: Option<String>,
    /// Whether the geometry came from a platform rather than from this solver.
    pub native: bool,
}

impl Provenance {
    /// The provenance of a run that used only this repository's own solver and painter.
    #[must_use]
    pub fn synthetic(measurer: impl Into<String>, painter: Option<String>) -> Self {
        Self {
            measurer: measurer.into(),
            painter,
            target: None,
            toolchain: None,
            native: false,
        }
    }
}

/// What one verification found, and everything a reader needs to judge it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Report {
    /// Which component.
    pub component: String,
    /// How wide, how tall and in which appearance it was looked at.
    pub viewport: preview::Viewport,
    /// Where the numbers came from.
    pub provenance: Provenance,
    /// What was found, worst first.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub findings: Vec<Finding>,
    /// What was not looked at, and why.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub uncovered: Vec<Uncovered>,
    /// How many pieces were looked at, so a reader can see a run that covered almost nothing.
    pub pieces: usize,
}

impl Report {
    /// Whether anything found would stop somebody using what was looked at.
    #[must_use]
    pub fn broken(&self) -> bool {
        self.findings
            .iter()
            .any(|finding| finding.weight == Weight::Broken)
    }

    /// Put the findings in the order a reader wants them: worst first, then by where they are.
    pub fn settle(&mut self) {
        self.findings.sort_by(|a, b| {
            a.weight
                .cmp(&b.weight)
                .then_with(|| a.kind.cmp(&b.kind))
                .then_with(|| a.piece.cmp(&b.piece))
        });
    }
}
