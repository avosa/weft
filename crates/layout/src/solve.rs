//! Where each piece sits, once everything has said how large it wants to be.
//!
//! The pass back. A stack hands out what it has along its own axis — what was asked for first,
//! then what is left over to whatever fills — and places each child across it by its alignment.
//! Everything lands in one flat list keyed by the identity the scene gave it.

use std::collections::BTreeMap;

use preview::scene::{Measure, Piece, PieceId, PieceKind, Scene, Way};
use serde::{Deserialize, Serialize};

use crate::measure::{Text, intrinsic};
use crate::{Rect, Room, Size};

/// Where one piece ended up.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Placed {
    /// Which piece.
    pub id: PieceId,
    /// Where it sits, in the units a design is drawn in.
    pub at: Rect,
    /// Whether its size came from somewhere this solver cannot see: a picture's own bytes, a
    /// component the application draws, a place the caller fills.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub elsewhere: bool,
}

/// A whole scene, laid out.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Laid {
    /// Where everything is, by the identity the scene gave it.
    pub places: BTreeMap<PieceId, Placed>,
    /// What measured the words, so a report never reads an approximate width as a native one.
    pub measurer: String,
    /// How large the whole thing came out, which may be taller than the room it was given.
    pub size: Size,
}

impl Laid {
    /// Where one piece ended up.
    #[must_use]
    pub fn at(&self, id: &PieceId) -> Option<&Placed> {
        self.places.get(id)
    }

    /// Every piece whose size came from somewhere this solver cannot see.
    pub fn elsewhere(&self) -> impl Iterator<Item = &Placed> {
        self.places.values().filter(|placed| placed.elsewhere)
    }
}

/// Lay a scene out in the room its viewport gives it.
#[must_use]
pub fn solve(scene: &Scene, text: &dyn Text) -> Laid {
    let mut places = BTreeMap::new();
    let mut size = Size::none();
    if let Some(root) = scene.root.as_ref() {
        let room = Room::of(scene.viewport.width, scene.viewport.height);
        let measured = intrinsic(root, room, text);
        // The root takes the room it was given across, and as much down as it asked for: a screen
        // taller than its window is a screen that scrolls, not one that was cut off.
        let width = match root.style.width {
            Some(Measure::Fit) => measured.size.width,
            _ => scene.viewport.width,
        };
        let height = measured.size.height;
        size = Size::new(width, height);
        place(root, Rect::new(0.0, 0.0, width, height), text, &mut places);
    }
    Laid {
        places,
        measurer: text.called().to_owned(),
        size,
    }
}

/// Put one piece at a rectangle, and everything inside it inside that.
fn place(piece: &Piece, at: Rect, text: &dyn Text, out: &mut BTreeMap<PieceId, Placed>) {
    let measured = intrinsic(piece, Room::of(at.width, at.height), text);
    out.insert(
        piece.id.clone(),
        Placed {
            id: piece.id.clone(),
            at,
            elsewhere: measured.elsewhere,
        },
    );
    if piece.children.is_empty() {
        return;
    }
    let inner = at.inset(piece.style.padding.unwrap_or_default());
    // What is drawn over the rest is laid over the room they were given, adding nothing to it.
    for child in piece.drawn_over() {
        let held = intrinsic(child, Room::of(inner.width, inner.height), text);
        place(
            child,
            Rect::new(
                inner.x,
                inner.y,
                if fills(child, Way::Across) {
                    inner.width
                } else {
                    held.size.width
                },
                if fills(child, Way::Down) {
                    inner.height
                } else {
                    held.size.height
                },
            ),
            text,
            out,
        );
    }
    match &piece.kind {
        PieceKind::Stack { way } => along(piece, *way, inner, text, out),
        PieceKind::Scroll { way } => {
            // What scrolls is laid out as long as it is, and the window shows part of it. Where it
            // sits is still said, so a finding can name a row below the fold.
            let open = match way {
                Way::Across => Rect::new(inner.x, inner.y, f64::MAX / 4.0, inner.height),
                _ => Rect::new(inner.x, inner.y, inner.width, f64::MAX / 4.0),
            };
            along(piece, *way, open, text, out);
        }
        // A control, a shared component and anything else with children lays them over one another
        // in the room it has, which is what a layered stack does.
        _ => along(piece, Way::Over, inner, text, out),
    }
}

/// Hand out the room along one axis, then place each child across it.
fn along(
    piece: &Piece,
    way: Way,
    room: Rect,
    text: &dyn Text,
    out: &mut BTreeMap<PieceId, Placed>,
) {
    if matches!(way, Way::Over | Way::Both) {
        for child in piece.laid() {
            let held = intrinsic(child, Room::of(room.width, room.height), text);
            let width = fills(child, Way::Across).then_some(room.width);
            let height = fills(child, Way::Down).then_some(room.height);
            place(
                child,
                Rect::new(
                    room.x,
                    room.y,
                    width.unwrap_or(held.size.width),
                    height.unwrap_or(held.size.height),
                ),
                text,
                out,
            );
        }
        return;
    }
    if matches!(way, Way::Wrap) {
        wrapped(piece, room, text, out);
        return;
    }
    let gap = piece.style.gap.unwrap_or(0.0);
    let total = if matches!(way, Way::Across) {
        room.width
    } else {
        room.height
    };
    // What each child asked for, and which of them will take what is left over.
    let mut asked: Vec<f64> = Vec::with_capacity(piece.laid().len());
    let mut greedy: Vec<usize> = Vec::new();
    for (at, child) in piece.laid().iter().enumerate() {
        let held = intrinsic(child, Room::of(room.width, room.height), text);
        let want = if matches!(way, Way::Across) {
            held.size.width
        } else {
            held.size.height
        };
        if matches!(child.kind, PieceKind::Room) || fills(child, way) {
            greedy.push(at);
            asked.push(0.0);
        } else {
            asked.push(want);
        }
    }
    #[expect(
        clippy::cast_precision_loss,
        reason = "a stack a component draws holds far fewer children than a float counts exactly"
    )]
    let gaps = gap * (piece.laid().len().saturating_sub(1)) as f64;
    let taken: f64 = asked.iter().sum::<f64>() + gaps;
    // What is left over, shared evenly between whatever asked to fill. Nothing shares a debt: a
    // stack whose children already overflow it gives the greedy ones nothing rather than a
    // negative measurement nobody can draw.
    let spare = (total - taken).max(0.0);
    #[expect(
        clippy::cast_precision_loss,
        reason = "a stack a component draws holds far fewer children than a float counts exactly"
    )]
    let each = if greedy.is_empty() {
        0.0
    } else {
        spare / greedy.len() as f64
    };
    for at in &greedy {
        asked[*at] = each;
    }
    let mut cursor = if matches!(way, Way::Across) {
        room.x
    } else {
        room.y
    };
    for (at, child) in piece.laid().iter().enumerate() {
        let want = asked[at];
        let held = intrinsic(child, Room::of(room.width, room.height), text);
        let rect = if matches!(way, Way::Across) {
            let height = if fills(child, Way::Down) {
                room.height
            } else {
                held.size.height.min(room.height)
            };
            Rect::new(cursor, room.y, want, height)
        } else {
            let width = if fills(child, Way::Across) {
                room.width
            } else {
                held.size.width.min(room.width)
            };
            Rect::new(room.x, cursor, width, want)
        };
        place(child, rect, text, out);
        cursor += want + gap;
    }
}

/// A row that wraps: each child at its own size, breaking onto the next line at the edge, the way
/// a paragraph breaks between words.
fn wrapped(piece: &Piece, room: Rect, text: &dyn Text, out: &mut BTreeMap<PieceId, Placed>) {
    let gap = piece.style.gap.unwrap_or(0.0);
    let mut x = 0.0;
    let mut y = 0.0;
    let mut line_height: f64 = 0.0;
    for child in piece.laid() {
        let held = intrinsic(
            child,
            Room {
                width: Some(room.width),
                height: None,
            },
            text,
        );
        if x > 0.0 && x + held.size.width > room.width {
            x = 0.0;
            y += line_height + gap;
            line_height = 0.0;
        }
        place(
            child,
            Rect::new(
                room.x + x,
                room.y + y,
                held.size.width.min(room.width),
                held.size.height,
            ),
            text,
            out,
        );
        x += held.size.width + gap;
        line_height = line_height.max(held.size.height);
    }
}

/// Whether a piece asked to take what is left over along one axis.
fn fills(piece: &Piece, way: Way) -> bool {
    let said = if matches!(way, Way::Across) {
        piece.style.width
    } else {
        piece.style.height
    };
    matches!(said, Some(Measure::Fill))
}
