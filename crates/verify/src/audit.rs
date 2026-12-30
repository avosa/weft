//! What a verification looks for in a laid-out scene.
//!
//! Each audit answers one question a person would ask looking at a screen, and answers it with a
//! number. Nothing here guesses at intent: an audit that cannot tell whether something is wrong
//! says nothing rather than saying something that has to be argued with every time it runs.

use layout::Laid;
use preview::scene::{Colour, Owner, Piece, PieceKind, Scene};

use crate::finding::{Finding, Measured, Uncovered, Weight};

/// How much smaller than a finger a target may be before it is a finding.
///
/// Forty-four points is what both phone platforms publish and what the web's own guidance lands
/// near. It is a constant so it can be argued with in one place.
const FINGER: f64 = 44.0;

/// How far past its parent's edge a piece may sit before it has overflowed.
///
/// Half a point, because a solver that rounds and a design that uses halves will otherwise argue
/// about a boundary nobody can see.
const SLACK: f64 = 0.5;

/// The least contrast ordinary words may have against what is behind them.
const READABLE: f64 = 4.5;

/// The least contrast large words may have.
const READABLE_LARGE: f64 = 3.0;

/// How large words have to be to count as large, in points.
const LARGE: f64 = 24.0;

/// Everything the audits find in one laid-out scene.
#[must_use]
pub fn audit(scene: &Scene, laid: &Laid) -> (Vec<Finding>, Vec<Uncovered>) {
    let mut found = Vec::new();
    let mut uncovered = Vec::new();
    // Whatever the preview could not resolve is not a finding about the design — it is a gap in
    // what was looked at, and it belongs in the report either way.
    for unknown in &scene.unknowns {
        uncovered.push(Uncovered {
            what: format!("piece {}", unknown.piece.as_str()),
            why: unknown.said.clone(),
        });
    }
    if let Some(root) = scene.root.as_ref() {
        walk(root, None, None, laid, &mut found, &mut uncovered);
    }
    (found, uncovered)
}

/// Every audit, on one piece and then on everything inside it.
fn walk(
    piece: &Piece,
    within: Option<&Piece>,
    ground: Option<Colour>,
    laid: &Laid,
    found: &mut Vec<Finding>,
    uncovered: &mut Vec<Uncovered>,
) {
    overflowed(piece, within, laid, found);
    reachable(piece, laid, found, uncovered);
    readable(piece, ground, found, uncovered);
    named(piece, found);
    // What is behind the next layer down: this piece's own ground where it paints one, and
    // otherwise whatever was behind this. A reader's eye does the same — it does not stop one
    // level up and give in.
    let under = piece
        .style
        .ground
        .filter(|paint| !paint.is_clear())
        .or(ground);
    for child in &piece.children {
        walk(child, Some(piece), under, laid, found, uncovered);
    }
}

/// Whether a piece sits past the edge of what holds it.
fn overflowed(piece: &Piece, within: Option<&Piece>, laid: &Laid, found: &mut Vec<Finding>) {
    let (Some(parent), Some(here)) = (within, laid.at(&piece.id)) else {
        return;
    };
    let Some(around) = laid.at(&parent.id) else {
        return;
    };
    // What scrolls is meant to be longer than its window; that is the whole point of it.
    if matches!(parent.kind, PieceKind::Scroll { .. }) {
        return;
    }
    let past_right = here.at.right() - around.at.right();
    let past_bottom = here.at.bottom() - around.at.bottom();
    if past_right > SLACK {
        found.push(Finding {
            kind: "overflow".to_owned(),
            weight: Weight::Broken,
            piece: piece.id.clone(),
            said: format!(
                "sits {past_right:.1} past the trailing edge of what holds it, so part of it is off the screen"
            ),
            at: piece.at,
            measured: Some(Measured {
                found: here.at.right(),
                wanted: Some(around.at.right()),
                tolerance: Some(SLACK),
                units: "points".to_owned(),
            }),
        });
    }
    if past_bottom > SLACK {
        found.push(Finding {
            kind: "overflow".to_owned(),
            weight: Weight::Broken,
            piece: piece.id.clone(),
            said: format!(
                "sits {past_bottom:.1} below the bottom of what holds it, so part of it cannot be reached"
            ),
            at: piece.at,
            measured: Some(Measured {
                found: here.at.bottom(),
                wanted: Some(around.at.bottom()),
                tolerance: Some(SLACK),
                units: "points".to_owned(),
            }),
        });
    }
}

/// Whether something that can be acted on is large enough to act on.
fn reachable(piece: &Piece, laid: &Laid, found: &mut Vec<Finding>, uncovered: &mut Vec<Uncovered>) {
    if !matches!(piece.kind, PieceKind::Control) {
        return;
    }
    let Some(here) = laid.at(&piece.id) else {
        return;
    };
    // A control whose size came from somewhere this solver cannot see is not measured here: an
    // adapter's own target may be anything, and calling it small would be a guess.
    if here.elsewhere {
        uncovered.push(Uncovered {
            what: format!("the target of piece {}", piece.id.as_str()),
            why: "its size is the application's rather than this solver's".to_owned(),
        });
        return;
    }
    let smallest = here.at.width.min(here.at.height);
    if smallest + SLACK < FINGER {
        found.push(Finding {
            kind: "target".to_owned(),
            weight: Weight::Off,
            piece: piece.id.clone(),
            said: format!(
                "is {smallest:.0} across its narrower way, where a finger wants {FINGER:.0}"
            ),
            at: piece.at,
            measured: Some(Measured {
                found: smallest,
                wanted: Some(FINGER),
                tolerance: Some(SLACK),
                units: "points".to_owned(),
            }),
        });
    }
}

/// Whether words stand out enough from what is behind them to be read.
fn readable(
    piece: &Piece,
    ground: Option<Colour>,
    found: &mut Vec<Finding>,
    uncovered: &mut Vec<Uncovered>,
) {
    let PieceKind::Words { said } = &piece.kind else {
        return;
    };
    if said.is_empty() {
        return;
    }
    let Some(ink) = piece.style.ink else {
        return;
    };
    // What is behind the words: the nearest ground above them. Where nothing names one, there is
    // nothing to measure against and the audit says so rather than assuming a white page.
    let Some(ground) = piece
        .style
        .ground
        .filter(|paint| !paint.is_clear())
        .or(ground)
    else {
        uncovered.push(Uncovered {
            what: format!("the contrast of piece {}", piece.id.as_str()),
            why: "nothing nearby names what is behind the words".to_owned(),
        });
        return;
    };
    // Words over a picture are over whatever the picture is, which this does not have. Saying they
    // are unreadable against a card's ground would be measuring the wrong thing.
    if ground.alpha < 255 {
        uncovered.push(Uncovered {
            what: format!("the contrast of piece {}", piece.id.as_str()),
            why: "what is behind the words shows through, so what they sit on is not known"
                .to_owned(),
        });
        return;
    }
    let ratio = contrast(ink, ground);
    let size = piece.style.type_style.as_ref().map_or(17.0, |set| set.size);
    let weight = piece
        .style
        .type_style
        .as_ref()
        .map_or(400, |set| set.weight);
    // Large words carry on less contrast, which is what every guideline says and what the eye
    // agrees with: the threshold is the size and the weight together.
    let least = if size >= LARGE || (size >= 18.0 && weight >= 700) {
        READABLE_LARGE
    } else {
        READABLE
    };
    if ratio + 0.05 < least {
        found.push(Finding {
            kind: "contrast".to_owned(),
            weight: Weight::Off,
            piece: piece.id.clone(),
            said: format!(
                "stands at {ratio:.1} to 1 against what is behind it, where {least:.1} is \
                 readable: {} on {}",
                said_colour(ink),
                said_colour(ground)
            ),
            at: piece.at,
            measured: Some(Measured {
                found: ratio,
                wanted: Some(least),
                tolerance: Some(0.05),
                units: "ratio".to_owned(),
            }),
        });
    }
}

/// Whether something that can be acted on says what it is.
fn named(piece: &Piece, found: &mut Vec<Finding>) {
    if !matches!(piece.kind, PieceKind::Control) || piece.says.hidden {
        return;
    }
    if piece.says.label.is_some() {
        return;
    }
    // A control holding words says what it is by holding them. One holding only a mark says
    // nothing at all to somebody who cannot see the mark.
    let has_words = piece
        .walk()
        .any(|under| matches!(&under.kind, PieceKind::Words { said } if !said.is_empty()));
    if has_words {
        return;
    }
    found.push(Finding {
        kind: "unnamed".to_owned(),
        weight: Weight::Broken,
        piece: piece.id.clone(),
        said: "can be acted on and says nothing, so a reader hears only that it is a button"
            .to_owned(),
        at: piece.at,
        measured: None,
    });
}

/// A colour as a report writes it, so a finding names what it measured rather than only the ratio.
fn said_colour(colour: Colour) -> String {
    if colour.alpha == 255 {
        return format!("#{:02x}{:02x}{:02x}", colour.red, colour.green, colour.blue);
    }
    format!(
        "#{:02x}{:02x}{:02x}{:02x}",
        colour.red, colour.green, colour.blue, colour.alpha
    )
}

/// How far apart two colours are, as the ratio every guideline is written in.
#[must_use]
pub fn contrast(ink: Colour, ground: Colour) -> f64 {
    // Ink that shows what is behind it is read against what it is over, mixed by its own solidity.
    let ink = if ink.alpha == 255 {
        ink
    } else {
        over(ink, ground)
    };
    let (a, b) = (brightness(ink), brightness(ground));
    let (high, low) = if a > b { (a, b) } else { (b, a) };
    (high + 0.05) / (low + 0.05)
}

/// One colour over another, by its own solidity.
fn over(ink: Colour, ground: Colour) -> Colour {
    let share = f64::from(ink.alpha) / 255.0;
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a blend of two bytes by a share of one is a byte"
    )]
    let mix = |a: u8, b: u8| -> u8 {
        f64::from(a)
            .mul_add(share, f64::from(b) * (1.0 - share))
            .round() as u8
    };
    Colour::new(
        mix(ink.red, ground.red),
        mix(ink.green, ground.green),
        mix(ink.blue, ground.blue),
        255,
    )
}

/// How bright a colour is, the way every contrast guideline measures it.
fn brightness(colour: Colour) -> f64 {
    let channel = |value: u8| -> f64 {
        let share = f64::from(value) / 255.0;
        if share <= 0.040_45 {
            share / 12.92
        } else {
            ((share + 0.055) / 1.055).powf(2.4)
        }
    };
    0.0722f64.mul_add(
        channel(colour.blue),
        0.2126f64.mul_add(channel(colour.red), 0.7152 * channel(colour.green)),
    )
}

/// Everything a scene says is somebody else's, as uncovered ground.
///
/// A report that looked at a screen made mostly of the application's own components has looked at
/// very little, and has to say so.
#[must_use]
pub fn elsewhere(scene: &Scene) -> Vec<Uncovered> {
    scene
        .pieces()
        .filter(|piece| matches!(piece.owner, Owner::App | Owner::Caller))
        .map(|piece| Uncovered {
            what: format!("piece {}", piece.id.as_str()),
            why: match piece.owner {
                Owner::App => "the application draws it".to_owned(),
                _ => "whoever called the component fills it".to_owned(),
            },
        })
        .collect()
}
