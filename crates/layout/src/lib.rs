//! Where everything in a scene ends up.
//!
//! One pass down to ask each piece how large it wants to be, and one pass back to tell it how
//! large it may be and where it sits. The answer is a rectangle per piece, named by the same
//! identity the scene gave it, so a finding about a position points at something a person can
//! find in the source.
//!
//! This is the development solver, not a platform's. It is deterministic — the same scene at the
//! same width lands in the same place every time, on any machine — and it is honest about what it
//! cannot know: a piece whose size is the application's or the platform's is placed with the room
//! it was given and marked as measured elsewhere, never guessed at.
//!
//! Nothing here parses or reads anything. A scene arrives from the one compiler by way of the
//! preview, and this measures it.

mod measure;
mod solve;

pub use measure::{Blocks, Measured, Text, intrinsic};
pub use solve::{Laid, Placed, solve};

use serde::{Deserialize, Serialize};

/// A rectangle, in the units a design is drawn in.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Rect {
    /// How far from the leading edge.
    pub x: f64,
    /// How far from the top.
    pub y: f64,
    /// How wide.
    pub width: f64,
    /// How tall.
    pub height: f64,
}

impl Rect {
    /// A rectangle from its corner and its size.
    #[must_use]
    pub const fn new(x: f64, y: f64, width: f64, height: f64) -> Self {
        Self {
            x,
            y,
            width,
            height,
        }
    }

    /// The far edge across.
    #[must_use]
    pub fn right(&self) -> f64 {
        self.x + self.width
    }

    /// The far edge down.
    #[must_use]
    pub fn bottom(&self) -> f64 {
        self.y + self.height
    }

    /// Whether this holds another whole.
    #[must_use]
    pub fn holds(&self, other: &Self) -> bool {
        other.x >= self.x
            && other.y >= self.y
            && other.right() <= self.right()
            && other.bottom() <= self.bottom()
    }

    /// What this and another have in common, where they overlap at all.
    #[must_use]
    pub fn shared(&self, other: &Self) -> Option<Self> {
        let x = self.x.max(other.x);
        let y = self.y.max(other.y);
        let right = self.right().min(other.right());
        let bottom = self.bottom().min(other.bottom());
        if right <= x || bottom <= y {
            return None;
        }
        Some(Self::new(x, y, right - x, bottom - y))
    }

    /// The same rectangle pulled in by a space on each side.
    #[must_use]
    pub fn inset(&self, by: preview::scene::Edges) -> Self {
        Self::new(
            self.x + by.leading,
            self.y + by.top,
            (self.width - by.across()).max(0.0),
            (self.height - by.down()).max(0.0),
        )
    }
}

/// How large something wants to be before anything tells it how large it may be.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Size {
    /// How wide.
    pub width: f64,
    /// How tall.
    pub height: f64,
}

impl Size {
    /// A size from its two measurements.
    #[must_use]
    pub const fn new(width: f64, height: f64) -> Self {
        Self { width, height }
    }

    /// Nothing at all.
    #[must_use]
    pub const fn none() -> Self {
        Self::new(0.0, 0.0)
    }
}

/// How much room something has to lay itself out in.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Room {
    /// The most it may take across. Unbounded where the thing around it has not said.
    pub width: Option<f64>,
    /// The most it may take down.
    pub height: Option<f64>,
}

impl Room {
    /// Room with a ceiling on both measurements.
    #[must_use]
    pub const fn of(width: f64, height: f64) -> Self {
        Self {
            width: Some(width),
            height: Some(height),
        }
    }

    /// Room with no ceiling at all, which is what a scrolling region gives what is inside it.
    #[must_use]
    pub const fn open() -> Self {
        Self {
            width: None,
            height: None,
        }
    }

    /// The same room with its width fixed and its height left open.
    #[must_use]
    pub const fn across(width: f64) -> Self {
        Self {
            width: Some(width),
            height: None,
        }
    }

    /// How much room is left after something takes a space on each side.
    #[must_use]
    pub fn inset(&self, by: preview::scene::Edges) -> Self {
        Self {
            width: self.width.map(|room| (room - by.across()).max(0.0)),
            height: self.height.map(|room| (room - by.down()).max(0.0)),
        }
    }
}
