//! A laid-out scene painted to pixels.
//!
//! The painter that ships is deliberately plain: grounds, corners, rules and blocks where words
//! go. It is not a text engine and will never be one, and every image it makes says so — an image
//! carries the name of what drew it, and a comparison that reads one knows it is looking at an
//! approximation rather than at what a phone would put on a screen.
//!
//! The real thing is the other half: [`Capture`], the interface a platform harness answers. A
//! harness builds the generated source for a target in a work directory of its own, runs it, and
//! hands back pixels and the accessible geometry the platform itself reports. Nothing here reaches
//! into generated application code — the arrow goes one way, from generated source into a native
//! harness, and never back.

mod paint;
mod png;

pub use paint::{Blocks, Painter, paint};
pub use png::write as to_png;

use serde::{Deserialize, Serialize};

/// A picture, in the channels a file writes.
#[derive(Clone, Debug, PartialEq)]
pub struct Image {
    /// How wide, in pixels.
    pub width: u32,
    /// How tall.
    pub height: u32,
    /// Four bytes a pixel, row by row from the top.
    pub pixels: Vec<u8>,
    /// How many pixels to one unit of the design, so a report can say what it was drawn at.
    pub scale: f64,
    /// What drew it. An image from the painter that ships says so, and so does one captured from
    /// a platform: a comparison that cannot tell them apart would call an approximation a fact.
    pub drawn_by: String,
}

impl Image {
    /// A picture of a size, with nothing painted on it yet.
    #[must_use]
    pub fn blank(width: u32, height: u32, scale: f64, drawn_by: impl Into<String>) -> Self {
        Self {
            width,
            height,
            pixels: vec![0; (width as usize) * (height as usize) * 4],
            scale,
            drawn_by: drawn_by.into(),
        }
    }

    /// The four channels of one pixel.
    #[must_use]
    pub fn at(&self, x: u32, y: u32) -> Option<[u8; 4]> {
        if x >= self.width || y >= self.height {
            return None;
        }
        let at = ((y as usize) * (self.width as usize) + (x as usize)) * 4;
        Some([
            self.pixels[at],
            self.pixels[at + 1],
            self.pixels[at + 2],
            self.pixels[at + 3],
        ])
    }

    /// Paint one pixel, over whatever is already there.
    pub fn put(&mut self, x: u32, y: u32, colour: preview::scene::Colour) {
        if x >= self.width || y >= self.height || colour.alpha == 0 {
            return;
        }
        let at = ((y as usize) * (self.width as usize) + (x as usize)) * 4;
        if colour.alpha == 255 {
            self.pixels[at] = colour.red;
            self.pixels[at + 1] = colour.green;
            self.pixels[at + 2] = colour.blue;
            self.pixels[at + 3] = 255;
            return;
        }
        // Over what is there, in the ordinary way: the new colour by its own solidity, the old one
        // by what is left.
        let over = f64::from(colour.alpha) / 255.0;
        for (channel, value) in [colour.red, colour.green, colour.blue]
            .into_iter()
            .enumerate()
        {
            let under = f64::from(self.pixels[at + channel]);
            #[expect(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                reason = "a blend of two bytes by a share of one is a byte"
            )]
            let mixed = f64::from(value).mul_add(over, under * (1.0 - over)).round() as u8;
            self.pixels[at + channel] = mixed;
        }
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "a blend of two bytes by a share of one is a byte"
        )]
        let alpha = f64::from(colour.alpha)
            .mul_add(1.0, f64::from(self.pixels[at + 3]) * (1.0 - over))
            .min(255.0)
            .round() as u8;
        self.pixels[at + 3] = alpha;
    }
}

/// What a platform harness answers: pixels, and the geometry the platform itself reports.
///
/// This is the interface, not an implementation. A harness lives under `tools/native-preview`,
/// builds the generated source for one target in a work directory of its own, and reports what it
/// found. Weft never reaches into generated application code to do it.
pub trait Capture {
    /// Which target this captures, as the registry names it.
    fn target(&self) -> &str;

    /// Whether this capture can run here at all: a simulator that is not installed, a browser that
    /// is not present, a toolchain that is missing. A capture that cannot run says so rather than
    /// returning nothing and being read as finding nothing.
    fn available(&self) -> Availability;

    /// Build and run the generated source, and hand back what the platform drew and reported.
    ///
    /// # Errors
    /// Returns what went wrong, in a sentence, where the harness could not produce a capture.
    fn capture(&self, scene: &preview::Scene) -> Result<Captured, String>;
}

/// Whether a capture can run, and why not where it cannot.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "available", rename_all = "lowercase")]
pub enum Availability {
    /// It can run, with this toolchain.
    Ready {
        /// What the harness is built against, so a report carries its provenance.
        toolchain: String,
    },
    /// It cannot run here, for this reason.
    Absent {
        /// Why, in a sentence somebody can act on.
        why: String,
    },
}

/// What a platform harness found.
#[derive(Clone, Debug, PartialEq)]
pub struct Captured {
    /// What it drew.
    pub image: Image,
    /// Where the platform itself says each piece ended up, by the scene's own names, where the
    /// harness could report it. A platform that reports nothing leaves this empty, and a report
    /// says the geometry is the solver's rather than the platform's.
    pub geometry: Vec<layout::Placed>,
    /// What the harness was built against.
    pub toolchain: String,
}
