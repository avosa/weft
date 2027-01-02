//! What a component promises to look like, in the words the design is written in.
//!
//! Every section here is read off the component itself rather than written beside it: an author
//! says a padding once, in a token, and the contract is what that says about the component as a
//! whole. It is the artefact a report quotes, a reviewer reads and a capture is compared against,
//! so it names tokens rather than numbers — a number is a value at one width on one device, and a
//! token is what the design decided.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::{TokenRef, WidthClass};

/// One axis of the contract, as a primitive speaks for it. A section a primitive has no axis for
/// is not a section it left unsaid: a spacer has no type, a rule has no words, and nothing about
/// either is missing when they say nothing about it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Axis {
    /// How large it is and how it fills what holds it.
    Geometry,
    /// What it holds apart, inside and between.
    Spacing,
    /// How its words are set.
    Type,
    /// What it paints with.
    Colour,
    /// Its hairlines and its corners.
    Edges,
    /// What it can be acted on with.
    Interaction,
    /// What it tells assistive technology.
    Accessibility,
}

/// A component's whole contract: one section per axis the engineering brief names, each holding
/// what the component actually says about that axis.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Contract {
    /// What it is called.
    pub component: String,
    /// How large it is and how it fills what holds it.
    pub geometry: Geometry,
    /// What it holds apart, inside and between.
    pub spacing: Spacing,
    /// How its words are set.
    pub type_styles: BTreeSet<TokenRef>,
    /// Every colour it paints with, in the tokens it names them by.
    pub colour: Colour,
    /// Its hairlines and its corners.
    pub edges: Edges,
    /// What it casts a shadow in, and how far.
    pub shadows: Shadows,
    /// The states it draws differently.
    pub states: BTreeSet<State>,
    /// How long a change takes and the line it follows.
    pub motion: Motion,
    /// What can be acted on, and how.
    pub interaction: Interaction,
    /// What it tells assistive technology.
    pub accessibility: Accessibility,
    /// What it says differently at each width class it speaks for: the axes that change, and
    /// whether the arrangement itself does. A class nothing is written for is not here at all.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub adaptive: BTreeMap<WidthClass, BTreeSet<Axis>>,
    /// The width classes where the arrangement itself is written again rather than a value
    /// changing inside it.
    #[serde(skip_serializing_if = "BTreeSet::is_empty")]
    pub rearranged: BTreeSet<WidthClass>,
    /// What it came out as at each cell it was measured at, where it was measured: a contract
    /// says what a component promises, and this is what it does. Absent until asked for, because
    /// measuring means resolving and placing the whole component at every cell.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub measured: Option<Measured>,
    /// What each primitive in it left unsaid on an axis it speaks for: a word with no type, a
    /// control with nothing to announce. Counted per axis, because one of these is a question and
    /// twenty is a component drawing with the platform's own defaults.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub unsaid: BTreeMap<Axis, usize>,
}

/// How large a component is and how it fills what holds it, as the set of things that are true
/// about it: four flags beside one another say less than the names of what holds.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Geometry {
    /// What is true of how it takes its room.
    pub holds: BTreeSet<Holding>,
}

/// One thing that is true about how a component takes the room it is given.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Holding {
    /// Something in it takes the width it is offered.
    FillsAcross,
    /// Something in it takes the height it is offered.
    FillsAlong,
    /// Something in it is held to a ratio.
    KeepsARatio,
    /// The author has confirmed it draws the same at every width.
    SameAtEveryWidth,
}

/// What a component holds apart: the space inside it and the space between its children.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Spacing {
    /// The tokens its padding is written in.
    pub padding: BTreeSet<TokenRef>,
    /// The tokens its gaps are written in.
    pub gaps: BTreeSet<TokenRef>,
}

/// Every colour a component paints with, by where it paints it.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Colour {
    /// What it writes in.
    pub foreground: BTreeSet<TokenRef>,
    /// What it writes on.
    pub background: BTreeSet<TokenRef>,
}

/// A component's hairlines and corners.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Edges {
    /// The colours its hairlines are drawn in.
    pub borders: BTreeSet<TokenRef>,
    /// The corner radii it is clipped with.
    pub radii: BTreeSet<TokenRef>,
}

/// What a component came out as when it was drawn: what it wanted at each cell, and whether those
/// agree.
///
/// A size that never changes is not the same claim as an arrangement that never changes: a row
/// whose arrangement is fixed still takes the width it is given, and a badge that comes out
/// eighteen points wide everywhere has said nothing about its arrangement. Both are facts, and
/// the contract carries them apart.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Measured {
    /// How large it came out at each cell, by the cell's own name.
    pub at: BTreeMap<String, Size>,
    /// Whether it wanted the same size at every cell.
    pub steady: bool,
}

/// How large something came out, in density-independent units.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Size {
    /// How wide.
    pub width: f64,
    /// How tall.
    pub height: f64,
}

/// What a component casts a shadow in. Every target approximates a shadow its own way, which is
/// the one difference the contract states rather than refuses: iOS draws a blur, Compose draws an
/// elevation and a browser draws a box shadow, and the colour and the reach are what they agree
/// on.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Shadows {
    /// The colours they are cast in.
    pub cast_in: BTreeSet<TokenRef>,
    /// How many are cast.
    pub count: usize,
}

/// A state a component draws differently from its rest.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum State {
    /// A finger or a pointer is on it.
    Pressed,
    /// It cannot be acted on.
    Disabled,
    /// A keyboard or a remote has it.
    Focused,
    /// It is the chosen one of its kind.
    Selected,
    /// Something it is waiting on is in flight.
    Loading,
}

/// How long a change takes and the line it follows.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Motion {
    /// The durations it moves over.
    pub durations: BTreeSet<TokenRef>,
    /// The curves it follows, where it names its own.
    pub curves: BTreeSet<TokenRef>,
    /// Whether it keeps something moving rather than moving once.
    pub keeps_moving: bool,
}

/// What can be acted on in a component, and how.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Interaction {
    /// How many controls it draws.
    pub controls: usize,
    /// Whether anything in it answers a second tap.
    pub answers_twice: bool,
    /// Whether anything that answers a tap is not a control, which every target has to be told
    /// about separately.
    pub taps_outside_a_control: bool,
}

/// What a component tells assistive technology.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Accessibility {
    /// How many things it names.
    pub named: usize,
    /// How many say what they read as right now.
    pub valued: usize,
    /// How many are headings.
    pub headings: usize,
    /// How many say whether they are the chosen one.
    pub selectable: usize,
    /// How many are read as one thing with what is inside them.
    pub merged: usize,
    /// How many are hidden from a reader.
    pub hidden: usize,
    /// How many say where they fall in the order a reader walks the screen.
    pub ordered: usize,
}
