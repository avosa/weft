//! How large each piece wants to be, before anything tells it how large it may be.
//!
//! The pass down. A stack asks its children and adds them along its own axis; a line of words is
//! measured from the type it is set in; a picture, an adapter and a slot are measured by whoever
//! owns them, which is not this.

use preview::scene::{Measure, Piece, PieceKind, Style, Way};

use crate::{Room, Size};

/// The waiting mark's side, the same on every target.
const MARK: f64 = 20.0;

/// How large a piece wants to be, and whether that answer is this solver's to give.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Measured {
    /// How large it wants to be.
    pub size: Size,
    /// Whether the size came from somewhere else: a picture whose bytes decide it, a component the
    /// application draws, a place the caller fills. The number beside it is what the piece was
    /// given rather than what it asked for, and a report says so rather than calling it measured.
    pub elsewhere: bool,
}

impl Measured {
    /// A size this solver worked out.
    #[must_use]
    pub const fn own(size: Size) -> Self {
        Self {
            size,
            elsewhere: false,
        }
    }

    /// A size somebody else decides.
    #[must_use]
    pub const fn theirs(size: Size) -> Self {
        Self {
            size,
            elsewhere: true,
        }
    }
}

/// How large a piece wants to be in the room it is offered.
///
/// A size the component stated wins over what is inside it: a component that says it is 44 across
/// is 44 across whatever it holds, which is what a stated size means on every platform.
#[must_use]
pub fn intrinsic(piece: &Piece, room: Room, text: &dyn Text) -> Measured {
    let padding = piece.style.padding.unwrap_or_default();
    let inner = room.inset(padding);
    let held = inside(piece, inner, text);
    // A size the component stated is the whole of it, edge to edge, which is what a stated frame
    // means on every platform: the space inside it is taken out of that rather than added to it.
    // Where nothing was stated, the size is what is inside plus the space around it.
    let mut width = stated(
        piece.style.width,
        held.size.width + padding.across(),
        room.width,
    );
    let mut height = stated(
        piece.style.height,
        held.size.height + padding.down(),
        room.height,
    );
    // Space said after a size is space around it, as every target draws it — and only where a
    // size was said at all: an axis nobody sized already counts what is around it, and counting
    // it twice made a cell half as tall again as it is drawn.
    if piece.style.padding_outside {
        if numbered(piece.style.width) {
            width += padding.across();
        }
        if numbered(piece.style.height) {
            height += padding.down();
        }
    }
    // How wide against how tall, where the component said one and let the other follow: a tile
    // that fills its row and keeps its shape is as tall as its width divided by its ratio.
    let (width, height) = shaped(piece, width, height);
    Measured {
        size: Size::new(width, height),
        elsewhere: held.elsewhere,
    }
}

/// Whether a size says a number rather than how to share what there is: space said after a
/// number is space around that number, and space said after a fill is inside what it filled.
const fn numbered(said: Option<Measure>) -> bool {
    matches!(said, Some(Measure::Fixed { .. } | Measure::Most { .. }))
}

/// A size held to the ratio the component stated, where it stated one. The dimension the layout
/// settled stands; the other follows from it, so a row of tiles keeps their shape at every width.
fn shaped(piece: &Piece, width: f64, height: f64) -> (f64, f64) {
    let Some(aspect) = piece.style.aspect.filter(|ratio| *ratio > 0.0) else {
        return (width, height);
    };
    if piece.style.height.is_none() && width > 0.0 {
        return (width, width / aspect);
    }
    if piece.style.width.is_none() && height > 0.0 {
        return (height * aspect, height);
    }
    (width, height)
}

/// What a stated size resolves to against what is inside and what is around.
fn stated(said: Option<Measure>, wants: f64, room: Option<f64>) -> f64 {
    match said {
        Some(Measure::Fixed { at }) => at,
        // Filling is as much as there is. Where nothing has said how much there is, filling is
        // what is inside it: a column with no ceiling cannot fill one.
        Some(Measure::Fill) => room.unwrap_or(wants),
        Some(Measure::Most { at }) => wants.min(at).min(room.unwrap_or(at)),
        Some(Measure::Fit) | None => room.map_or(wants, |room| wants.min(room)),
    }
}

/// How large what is inside a piece wants to be.
fn inside(piece: &Piece, room: Room, text: &dyn Text) -> Measured {
    match &piece.kind {
        PieceKind::Words { said } => Measured::own(text.measure(said, &piece.style, room.width)),
        // A picture's own size is in its bytes, which this does not have; what the application
        // draws is the application's to measure; and what a caller puts in a slot is the caller's.
        // None of the three is guessed at: each is given the room it has, and marked.
        PieceKind::Picture { .. } | PieceKind::Adapted { .. } | PieceKind::Slot { .. } => {
            Measured::theirs(Size::new(
                room.width.unwrap_or(0.0),
                room.height.unwrap_or(0.0),
            ))
        }
        PieceKind::Rule => Measured::own(Size::new(room.width.unwrap_or(0.0), 1.0)),
        // A waiting mark is twenty points square unless the element sized it.
        PieceKind::Mark => Measured::own(Size::new(MARK, MARK)),
        // Room pushes its neighbours apart and wants nothing of its own; what it ends up with is
        // whatever a stack has left over.
        PieceKind::Room => Measured::own(Size::none()),
        PieceKind::Stack { way: Way::Wrap } => wrapped(piece, room, text),
        PieceKind::Stack { way } => stack(piece, *way, room, text),
        // What scrolls is measured against open room along the way it scrolls, because a column
        // that scrolls is as long as it is rather than as long as the window.
        PieceKind::Scroll { way } => {
            let open = match way {
                Way::Down => Room {
                    width: room.width,
                    height: None,
                },
                Way::Across => Room {
                    width: None,
                    height: room.height,
                },
                Way::Both | Way::Over | Way::Wrap => Room::open(),
            };
            let held = stack(piece, Way::Down, open, text);
            Measured {
                size: Size::new(
                    held.size.width.min(room.width.unwrap_or(held.size.width)),
                    held.size
                        .height
                        .min(room.height.unwrap_or(held.size.height)),
                ),
                elsewhere: held.elsewhere,
            }
        }
        // A control and a shared component are as large as what they hold.
        PieceKind::Control | PieceKind::Shared { .. } => stack(piece, Way::Over, room, text),
    }
}

/// How large a row that wraps wants to be: the widest line it ends up with, and every line's
/// height with a gap between them.
///
/// The width is what the children take rather than the room they were offered. Reporting the room
/// answered nought to the nought-width probe a hugging parent makes, so a bubble around a short
/// line collapsed and drew empty.
fn wrapped(piece: &Piece, room: Room, text: &dyn Text) -> Measured {
    let gap = piece.style.gap.unwrap_or(0.0);
    let total = room.width.unwrap_or(f64::MAX / 4.0);
    let mut elsewhere = false;
    let mut widest: f64 = 0.0;
    let mut across = 0.0;
    let mut line = 0.0;
    let mut line_height: f64 = 0.0;
    for child in piece.laid() {
        let held = intrinsic(
            child,
            Room {
                width: room.width,
                height: None,
            },
            text,
        );
        elsewhere |= held.elsewhere;
        // What the child would take on a line of its own decides where it goes: one that does not
        // fit in what is left takes the next line whole.
        if line > 0.0 && line + held.size.width > total {
            widest = widest.max(line - gap);
            across += line_height + gap;
            line = 0.0;
            line_height = 0.0;
        }
        line += held.size.width + gap;
        line_height = line_height.max(held.size.height);
    }
    widest = widest.max((line - gap).max(0.0));
    Measured {
        size: Size::new(widest, across + line_height),
        elsewhere,
    }
}

/// How large a stack of children wants to be.
fn stack(piece: &Piece, way: Way, room: Room, text: &dyn Text) -> Measured {
    let gap = piece.style.gap.unwrap_or(0.0);
    let mut along = 0.0;
    let mut across: f64 = 0.0;
    let mut elsewhere = false;
    let mut counted = 0usize;
    // What is drawn over the rest takes the size they settled on: it is measured where it is
    // placed, never among them. Counting it made a tile as tall as the tile and its mark.
    for child in piece.laid() {
        let held = intrinsic(child, room, text);
        elsewhere |= held.elsewhere;
        counted += 1;
        match way {
            Way::Down => {
                along += held.size.height;
                across = across.max(held.size.width);
            }
            Way::Across => {
                along += held.size.width;
                across = across.max(held.size.height);
            }
            Way::Over | Way::Both | Way::Wrap => {
                along = along.max(match way {
                    Way::Across => held.size.width,
                    _ => held.size.height,
                });
                across = across.max(match way {
                    Way::Across => held.size.height,
                    _ => held.size.width,
                });
            }
        }
    }
    if matches!(way, Way::Down | Way::Across) && counted > 1 {
        #[expect(
            clippy::cast_precision_loss,
            reason = "a stack a component draws holds far fewer children than a float counts exactly"
        )]
        let gaps = (counted - 1) as f64;
        along += gap * gaps;
    }
    // Across, the run is the width; down and layered alike, the run is the height.
    let size = if matches!(way, Way::Across) {
        Size::new(along, across)
    } else {
        Size::new(across, along)
    };
    Measured { size, elsewhere }
}

/// How large a run of words is, in the type it is set in.
///
/// Measuring text exactly means the platform's own font and the platform's own shaping, which is
/// not this solver's and never will be. What is here is a stated, deterministic approximation,
/// said to be one: every report that carries a position worked out from it says which measurer
/// gave the answer, so nobody reads an approximate width as a native one.
pub trait Text {
    /// How large this run of words is when set in this style, in at most this much room.
    fn measure(&self, said: &str, style: &Style, room: Option<f64>) -> Size;

    /// What the measurer is called, for a report that has to say where a number came from.
    fn called(&self) -> &'static str;
}

/// The measurer that ships: every letter a share of the type's own size.
///
/// It is deliberately crude and deliberately stated. A real font has a width per glyph and this
/// has one width for every glyph, so a line of narrow letters measures long and a line of wide
/// ones measures short. What it is good for is a layout that holds its shape — a row that would
/// overflow still overflows here — and what it is not good for is calling a difference of a few
/// points against a screenshot a fault.
#[derive(Clone, Copy, Debug, Default)]
pub struct Blocks;

/// How wide one letter is, as a share of the type's own size.
///
/// Two fifths is the ratio a mixed line of Latin letters sits near at the sizes an interface uses.
/// It is a constant because a constant can be checked, argued with and changed in one place.
const LETTER: f64 = 0.52;

/// How far apart two lines sit where the type does not say.
const LINES: f64 = 1.3;

impl Text for Blocks {
    fn measure(&self, said: &str, style: &Style, room: Option<f64>) -> Size {
        let set = style.type_style.as_ref();
        let size = set.map_or(17.0, |set| set.size);
        let tracking = set.and_then(|set| set.tracking).unwrap_or(0.0);
        let line = set
            .and_then(|set| set.line_height)
            .map_or(size * LINES, |height| {
                // A line height under four is a multiple of the size; anything larger is already
                // a measurement, which is how both are written in a design file.
                if height < 4.0 { size * height } else { height }
            });
        let per = size.mul_add(LETTER, tracking);
        let mut widest: f64 = 0.0;
        let mut lines = 0usize;
        for run in said.split('\n') {
            #[expect(
                clippy::cast_precision_loss,
                reason = "a line a component draws is far shorter than a float counts exactly"
            )]
            let width = run.chars().count() as f64 * per;
            match room {
                // Wrapped: as many lines as it takes, each as wide as there is room for.
                Some(room) if room > 0.0 && width > room => {
                    let wraps = (width / room).ceil();
                    #[expect(
                        clippy::cast_possible_truncation,
                        clippy::cast_sign_loss,
                        reason = "a run of words wraps into far fewer lines than a count holds"
                    )]
                    let taken = wraps as usize;
                    lines += taken.max(1);
                    widest = room;
                }
                _ => {
                    lines += 1;
                    widest = widest.max(width);
                }
            }
        }
        #[expect(
            clippy::cast_precision_loss,
            reason = "a run of words wraps into far fewer lines than a float counts exactly"
        )]
        let height = line * lines.max(1) as f64;
        Size::new(widest, height)
    }

    fn called(&self) -> &'static str {
        "blocks"
    }
}
