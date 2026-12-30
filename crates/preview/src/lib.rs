//! A component resolved for a moment: one set of values, one width, one appearance.
//!
//! This is the first half of looking at a component without running an application. The compiler
//! reads and checks it; this walks what the compiler produced and works out what it says — every
//! branch taken, every loop expanded, every token looked up, every interpolation filled.
//!
//! What comes out is a [`Scene`]: a tree of pieces with stable names, each saying who owns what it
//! draws and what it tells somebody who cannot see it. A scene holds no pixels and no positions,
//! because where things end up is the solver's answer and what they look like is the painter's.
//!
//! Nothing here invents a value. A component read with nothing to draw it with resolves to a scene
//! full of unknowns, each one placed and said, because a preview that filled its gaps with
//! plausible stand-ins would disagree with the application in exactly the places nobody looks.

pub mod evaluate;
pub mod given;
pub mod scene;

pub use evaluate::{Against, resolve};
pub use given::{Fixture, Given};
pub use scene::{Owner, Piece, PieceId, PieceKind, Scene, Style, Viewport, Way};
