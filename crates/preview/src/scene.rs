//! What a component resolves to for one set of values at one width: a tree of pieces, each with a
//! stable identity, where it came from, what it is drawn in, and what it tells somebody who cannot
//! see it.
//!
//! A scene is not a rendering. It holds no pixels and no positions — those are the solver's and
//! the painter's. It holds what the component *says*, with every branch taken and every loop
//! expanded, which is the thing a comparison, a repair or an assertion can actually reason about.

use serde::{Deserialize, Serialize};

/// Where a piece came from and what it is, said in a way that survives a redraw.
///
/// The path is the piece's place in the tree — the root is empty, its third child is `2`, that
/// child's first is `2.0` — so the same piece keeps its name while the values around it change.
/// Nothing in it is a pointer and nothing in it is random, which is what lets two scenes be
/// compared piece by piece and a finding point at something a person can find in the source.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct PieceId(pub String);

impl PieceId {
    /// The root of a scene.
    #[must_use]
    pub fn root() -> Self {
        Self(String::new())
    }

    /// The identity of one child of this piece.
    #[must_use]
    pub fn child(&self, at: usize) -> Self {
        if self.0.is_empty() {
            return Self(at.to_string());
        }
        Self(format!("{}.{at}", self.0))
    }

    /// The identity as it is written in a report.
    #[must_use]
    pub fn as_str(&self) -> &str {
        if self.0.is_empty() { "root" } else { &self.0 }
    }
}

/// Who owns what a piece draws, which decides what may be changed about it and by whom.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Owner {
    /// Weft's: a primitive the compiler arranges, whose style came from the component's source.
    Weft,
    /// The application's: an adapter, drawn by the platform's own code. What it looks like is not
    /// Weft's to know and not Weft's to change.
    App,
    /// The caller's: a slot, filled by whoever called the component.
    Caller,
}

/// Why something in a scene is not known.
///
/// An unknown is a first-class part of a scene rather than an omission from it. A preview that
/// quietly drew a sensible default where it had nothing would be a preview that disagrees with the
/// app in exactly the places nobody is looking.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Unknown {
    /// The piece it belongs to.
    pub piece: PieceId,
    /// What is not known, in a sentence.
    pub said: String,
    /// Where in the source it would have come from.
    pub at: diag::Span,
}

/// What a piece is.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "piece", rename_all = "lowercase")]
pub enum PieceKind {
    /// A stack of children, along one axis or layered.
    Stack {
        /// Which way it runs.
        way: Way,
    },
    /// Words, already resolved: every interpolation filled, every absence said.
    Words {
        /// What it says.
        said: String,
    },
    /// A picture, by the source it was given.
    Picture {
        /// Where it comes from, which may be a name a fixture never filled.
        from: Option<String>,
    },
    /// Something that can be acted on, holding what it is labelled with.
    Control,
    /// A line across.
    Rule,
    /// A mark that something is being waited on.
    Mark,
    /// Room taken to push its neighbours apart.
    Room,
    /// A scrolling region.
    Scroll {
        /// Which way it scrolls.
        way: Way,
    },
    /// A place the caller fills, named where the component named it.
    Slot {
        /// What the component called it, where it called it anything.
        called: Option<String>,
    },
    /// A component the application draws itself. What it holds is beyond the preview, by design.
    Adapted {
        /// The name the component calls it by.
        called: String,
    },
    /// Another Weft component, drawn into this scene in place.
    Shared {
        /// Its name.
        called: String,
    },
}

/// Which way a stack or a scroll runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Way {
    /// Down.
    Down,
    /// Across.
    Across,
    /// Layered, one over another.
    Over,
    /// Across, wrapping onto the next line at the edge.
    Wrap,
    /// Both, for a region that scrolls either way.
    Both,
}

/// What a piece is drawn in, resolved against the tokens for one theme and one width.
///
/// Every value here is already a number or a colour: nothing in a scene still refers to a token,
/// because a comparison against a reference image has nothing to look a token up in.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Style {
    /// The gap between children, where this holds any.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gap: Option<f64>,
    /// The space inside its own edge, on each side.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub padding: Option<Edges>,
    /// What it is painted on.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ground: Option<Colour>,
    /// What its words or its mark are painted in.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ink: Option<Colour>,
    /// How far its corners are turned.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub corner: Option<f64>,
    /// How wide it is, where it says.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub width: Option<Measure>,
    /// How tall it is, where it says.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub height: Option<Measure>,
    /// How its words are set.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub type_style: Option<TypeStyle>,
    /// How solid it is.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub opacity: Option<f64>,
    /// How wide it is against how tall, where the component said so rather than sizing both.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub aspect: Option<f64>,
    /// Whether the space around it was said after its size rather than before: a frame then a
    /// padding is a box of that size with the padding around it, which is what every target
    /// draws, and a padding then a frame is the size with the space taken out of it.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub padding_outside: bool,
}

/// A space on each of four sides.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Edges {
    /// Above.
    pub top: f64,
    /// Below.
    pub bottom: f64,
    /// At the leading edge, which is the left in a language read leftwards.
    pub leading: f64,
    /// At the trailing edge.
    pub trailing: f64,
}

impl Edges {
    /// The same space on all four sides.
    #[must_use]
    pub const fn all(space: f64) -> Self {
        Self {
            top: space,
            bottom: space,
            leading: space,
            trailing: space,
        }
    }

    /// How much is taken across.
    #[must_use]
    pub fn across(&self) -> f64 {
        self.leading + self.trailing
    }

    /// How much is taken down.
    #[must_use]
    pub fn down(&self) -> f64 {
        self.top + self.bottom
    }
}

/// How large something is, as the component said it.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "measure", rename_all = "lowercase")]
pub enum Measure {
    /// As large as what is inside it.
    Fit,
    /// As large as what is around it allows.
    Fill,
    /// Exactly this.
    Fixed {
        /// How large.
        at: f64,
    },
    /// No larger than this.
    Most {
        /// The ceiling.
        at: f64,
    },
}

/// A colour, in the channels a painter writes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Colour {
    /// Red, 0 to 255.
    pub red: u8,
    /// Green.
    pub green: u8,
    /// Blue.
    pub blue: u8,
    /// How solid, 0 to 255.
    pub alpha: u8,
}

impl Colour {
    /// A colour from the four channels.
    #[must_use]
    pub const fn new(red: u8, green: u8, blue: u8, alpha: u8) -> Self {
        Self {
            red,
            green,
            blue,
            alpha,
        }
    }

    /// Nothing at all, which is what a clear ground is.
    #[must_use]
    pub const fn clear() -> Self {
        Self::new(0, 0, 0, 0)
    }

    /// Whether anything of it would be painted.
    #[must_use]
    pub const fn is_clear(&self) -> bool {
        self.alpha == 0
    }
}

/// How words are set: the size, the weight, and the family where one is named.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TypeStyle {
    /// How tall the letters are.
    pub size: f64,
    /// How heavy, as the hundreds a type scale counts in.
    pub weight: u16,
    /// Which family, where the token named one. A style that names none takes the platform's own,
    /// which is a thing a synthetic renderer cannot know and says so.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub family: Option<String>,
    /// How far apart the lines sit, as a share of the size.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line_height: Option<f64>,
    /// How far apart the letters sit.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tracking: Option<f64>,
}

/// What a piece tells somebody who cannot see it.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Semantics {
    /// What it is called.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// What it is, where that is said.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub role: Option<String>,
    /// What it currently reads as.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<String>,
    /// Whether it is kept from assistive technology on purpose.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub hidden: bool,
    /// Whether it can be acted on at all.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub disabled: bool,
}

/// One piece of a resolved scene.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Piece {
    /// Its identity, stable across a redraw.
    pub id: PieceId,
    /// What it is.
    pub kind: PieceKind,
    /// Who owns what it draws.
    pub owner: Owner,
    /// What it is drawn in.
    pub style: Style,
    /// What it tells assistive technology.
    #[serde(skip_serializing_if = "is_quiet")]
    pub says: Semantics,
    /// Where in the source it came from.
    pub at: diag::Span,
    /// What is inside it.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub children: Vec<Piece>,
    /// How many of the last children are drawn over the rest rather than laid out among them:
    /// what is drawn over something takes that thing's size and adds nothing to it.
    #[serde(skip_serializing_if = "is_none", default)]
    pub over: usize,
}

const fn is_none(over: &usize) -> bool {
    *over == 0
}

fn is_quiet(says: &Semantics) -> bool {
    *says == Semantics::default()
}

impl Piece {
    /// The children laid out among one another.
    #[must_use]
    pub fn laid(&self) -> &[Piece] {
        let over = self.over.min(self.children.len());
        &self.children[..self.children.len() - over]
    }

    /// The children drawn over the rest, which take the size the rest settled on.
    #[must_use]
    pub fn drawn_over(&self) -> &[Piece] {
        let over = self.over.min(self.children.len());
        &self.children[self.children.len() - over..]
    }

    /// This piece and every piece under it, in the order they are drawn.
    pub fn walk(&self) -> impl Iterator<Item = &Piece> {
        let mut out: Vec<&Piece> = Vec::new();
        gather(self, &mut out);
        out.into_iter()
    }

    /// One piece under this one, by its identity.
    #[must_use]
    pub fn at(&self, id: &PieceId) -> Option<&Piece> {
        self.walk().find(|piece| &piece.id == id)
    }
}

fn gather<'a>(piece: &'a Piece, out: &mut Vec<&'a Piece>) {
    out.push(piece);
    for child in &piece.children {
        gather(child, out);
    }
}

/// How much room the thing around a component gave it, which is what a width class is read from.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Viewport {
    /// How wide.
    pub width: f64,
    /// How tall.
    pub height: f64,
    /// Which width class that width falls in.
    pub class: ir::WidthClass,
    /// Which appearance it is drawn in.
    pub theme: ir::Theme,
}

impl Viewport {
    /// A viewport of a given size, with the class read from the width.
    #[must_use]
    pub fn of(width: f64, height: f64, theme: ir::Theme) -> Self {
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "a viewport is a handful of hundreds of points"
        )]
        let class = ir::WidthClass::of_width(width.max(0.0) as u32);
        Self {
            width,
            height,
            class,
            theme,
        }
    }
}

/// One component, resolved for one set of values at one width in one appearance.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Scene {
    /// What the component is called.
    pub component: String,
    /// The room it was given.
    pub viewport: Viewport,
    /// What it drew, where it drew anything. A component whose whole body is behind a condition
    /// that the values do not satisfy draws nothing, which is a true answer rather than an error.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub root: Option<Piece>,
    /// Everything the preview did not know, each said and placed.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub unknowns: Vec<Unknown>,
}

impl Scene {
    /// Every piece in the scene, in the order they are drawn.
    pub fn pieces(&self) -> impl Iterator<Item = &Piece> {
        self.root.iter().flat_map(Piece::walk)
    }

    /// One piece, by its identity.
    #[must_use]
    pub fn at(&self, id: &PieceId) -> Option<&Piece> {
        self.root.as_ref().and_then(|root| root.at(id))
    }
}
