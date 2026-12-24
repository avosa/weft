//! Design tokens, in the DTCG 2025.10 format.
//!
//! Tokens come from the team's reference platform and carry its design to the other two. A token
//! holds a value per width class and per appearance, so a component is reasoned about in light
//! and dark at every width before it is called done.

mod dtcg;
mod set;
mod value;

pub use dtcg::{RawFile, RawToken, interpret, read, resolve_aliases};
pub use set::{Layer, TokenSet};
pub use value::{Color, Direction, FontWeight, Gradient, Stop, TokenValue, Typography};
