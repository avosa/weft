//! Painting a laid-out scene.
//!
//! Grounds, corners, rules, and a block where each line of words goes. What it is good for is
//! seeing an arrangement: a row that overflows, a card the wrong colour, a gap that is not there.
//! What it is not good for is judging letterforms, and it never claims to be.

use layout::Laid;
use preview::scene::{Colour, Piece, PieceKind, Scene};

use crate::Image;

/// What paints a scene. The one that ships is [`Blocks`]; a project may register its own.
pub trait Painter {
    /// What the painter is called, which every image it makes carries.
    fn called(&self) -> &'static str;

    /// Paint one piece at the rectangle the solver gave it.
    fn piece(&self, image: &mut Image, piece: &Piece, at: layout::Rect, scale: f64);
}

/// Paint a laid-out scene.
///
/// The image is as large as the layout came out rather than as large as the viewport, so a screen
/// that runs past its window is painted whole and a comparison can see what is below the fold.
#[must_use]
pub fn paint(scene: &Scene, laid: &Laid, painter: &dyn Painter, scale: f64) -> Image {
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a scene is a few thousand points at most, and scale a handful"
    )]
    let (width, height) = (
        (laid.size.width * scale).ceil().max(1.0) as u32,
        (laid.size.height * scale).ceil().max(1.0) as u32,
    );
    let mut image = Image::blank(width, height, scale, painter.called());
    if let Some(root) = scene.root.as_ref() {
        walk(&mut image, root, laid, painter, scale);
    }
    image
}

/// Paint a piece and then everything inside it, so what is drawn later sits over what came first.
fn walk(image: &mut Image, piece: &Piece, laid: &Laid, painter: &dyn Painter, scale: f64) {
    if let Some(placed) = laid.at(&piece.id) {
        painter.piece(image, piece, placed.at, scale);
    }
    for child in &piece.children {
        walk(image, child, laid, painter, scale);
    }
}

/// The painter that ships: grounds, corners, rules, and a block where words go.
#[derive(Clone, Copy, Debug, Default)]
pub struct Blocks;

/// How solid the block standing in for a line of words is.
///
/// Dark enough to see where the words are and light enough that nobody mistakes it for letters.
const WORDS: u8 = 148;

impl Painter for Blocks {
    fn called(&self) -> &'static str {
        "blocks"
    }

    fn piece(&self, image: &mut Image, piece: &Piece, at: layout::Rect, scale: f64) {
        let opacity = piece.style.opacity.unwrap_or(1.0).clamp(0.0, 1.0);
        if let Some(ground) = piece.style.ground
            && !ground.is_clear()
        {
            fill(
                image,
                at,
                piece.style.corner.unwrap_or(0.0),
                faded(ground, opacity),
                scale,
            );
        }
        match &piece.kind {
            // A rule is a hairline across whatever it is in.
            PieceKind::Rule => {
                let ink = piece.style.ink.unwrap_or(Colour::new(0, 0, 0, 40));
                fill(
                    image,
                    layout::Rect::new(at.x, at.y, at.width, at.height.max(1.0)),
                    0.0,
                    faded(ink, opacity),
                    scale,
                );
            }
            // A waiting mark is a disc in its ink, at the same tint as words: enough to see where
            // the wait is drawn and how big.
            PieceKind::Mark => {
                let ink = piece.style.ink.unwrap_or(Colour::new(0, 0, 0, 255));
                let set = Colour::new(ink.red, ink.green, ink.blue, WORDS);
                fill(
                    image,
                    at,
                    at.width.min(at.height) / 2.0,
                    faded(set, opacity),
                    scale,
                );
            }
            // Words are a block the height of their line and the width they measured, in the ink
            // they are set in: enough to see where the type sits and never enough to read.
            PieceKind::Words { said } if !said.is_empty() => {
                let ink = piece.style.ink.unwrap_or(Colour::new(0, 0, 0, 255));
                let set = Colour::new(ink.red, ink.green, ink.blue, WORDS);
                fill(image, at, 1.0, faded(set, opacity), scale);
            }
            // A picture, a component the application draws and a place the caller fills are
            // somebody else's. The painter leaves them as they came: a ground where one was given
            // and nothing where none was, rather than a grey rectangle that reads as content.
            _ => {}
        }
    }
}

/// A colour at a share of its own solidity.
fn faded(colour: Colour, by: f64) -> Colour {
    if by >= 1.0 {
        return colour;
    }
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a share of a byte is a byte"
    )]
    let alpha = (f64::from(colour.alpha) * by).round() as u8;
    Colour::new(colour.red, colour.green, colour.blue, alpha)
}

/// Fill a rectangle, with its corners turned where it asked.
fn fill(image: &mut Image, at: layout::Rect, corner: f64, colour: Colour, scale: f64) {
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a scene is a few thousand points at most, and scale a handful"
    )]
    let (left, top) = (
        (at.x * scale).round().max(0.0) as u32,
        (at.y * scale).round().max(0.0) as u32,
    );
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a scene is a few thousand points at most, and scale a handful"
    )]
    let (right, bottom) = (
        (at.right() * scale).round().max(0.0) as u32,
        (at.bottom() * scale).round().max(0.0) as u32,
    );
    let turn = corner * scale;
    for y in top..bottom.min(image.height) {
        for x in left..right.min(image.width) {
            if turn > 0.5 && outside_corner(x, y, left, top, right, bottom, turn) {
                continue;
            }
            image.put(x, y, colour);
        }
    }
}

/// Whether a pixel falls outside a turned corner.
fn outside_corner(x: u32, y: u32, left: u32, top: u32, right: u32, bottom: u32, turn: f64) -> bool {
    // The corner a pixel is nearest, where it is near one at all.
    let within = |near: u32, far: u32, at: u32| -> Option<f64> {
        if f64::from(at - near) < turn {
            return Some(f64::from(near) + turn - f64::from(at));
        }
        if f64::from(far.saturating_sub(at + 1)) < turn {
            return Some(f64::from(at + 1) - (f64::from(far) - turn));
        }
        None
    };
    let (Some(dx), Some(dy)) = (within(left, right, x), within(top, bottom, y)) else {
        return false;
    };
    dx.hypot(dy) > turn
}
