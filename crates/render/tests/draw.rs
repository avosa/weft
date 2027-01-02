//! A laid-out scene painted, and the file it writes.

use layout::{Blocks as Measures, solve};
use preview::scene::{
    Colour, Edges, Measure, Owner, Piece, PieceId, PieceKind, Scene, Semantics, Style, Viewport,
    Way,
};
use render::{Blocks, Image, paint, to_png};

fn piece(id: &str, kind: PieceKind, style: Style, children: Vec<Piece>) -> Piece {
    Piece {
        id: PieceId(id.to_owned()),
        kind,
        owner: Owner::Weft,
        style,
        says: Semantics::default(),
        at: diag::Span::default(),
        children,
        over: 0,
    }
}

fn card() -> Scene {
    let root = piece(
        "",
        PieceKind::Stack { way: Way::Down },
        Style {
            padding: Some(Edges::all(10.0)),
            ground: Some(Colour::new(255, 255, 255, 255)),
            height: Some(Measure::Fixed { at: 60.0 }),
            ..Style::default()
        },
        vec![piece(
            "0",
            PieceKind::Rule,
            Style {
                ink: Some(Colour::new(255, 0, 0, 255)),
                height: Some(Measure::Fixed { at: 20.0 }),
                ..Style::default()
            },
            Vec::new(),
        )],
    );
    Scene {
        component: "Card".to_owned(),
        viewport: Viewport::of(40.0, 60.0, ir::Theme::Light),
        root: Some(root),
        unknowns: Vec::new(),
    }
}

#[test]
fn a_ground_is_painted_and_what_sits_on_it_goes_over() {
    let scene = card();
    let laid = solve(&scene, &Measures);
    let image = paint(&scene, &laid, &Blocks, 1.0);
    assert_eq!((image.width, image.height), (40, 60));
    // The card's own ground, in a corner nothing else reaches.
    assert_eq!(image.at(1, 1), Some([255, 255, 255, 255]));
    // The rule, inside the padding.
    assert_eq!(image.at(20, 12), Some([255, 0, 0, 255]));
}

#[test]
fn an_image_says_what_drew_it() {
    let scene = card();
    let laid = solve(&scene, &Measures);
    assert_eq!(paint(&scene, &laid, &Blocks, 1.0).drawn_by, "blocks");
}

#[test]
fn drawing_at_a_scale_makes_a_larger_picture_of_the_same_thing() {
    let scene = card();
    let laid = solve(&scene, &Measures);
    let image = paint(&scene, &laid, &Blocks, 2.0);
    assert_eq!((image.width, image.height), (80, 120));
    assert_eq!(image.scale, 2.0);
    assert_eq!(image.at(2, 2), Some([255, 255, 255, 255]));
}

#[test]
fn what_somebody_else_owns_is_left_as_it_came() {
    let root = piece(
        "",
        PieceKind::Stack { way: Way::Down },
        Style::default(),
        vec![piece(
            "0",
            PieceKind::Adapted {
                called: "Avatar".to_owned(),
            },
            Style {
                height: Some(Measure::Fixed { at: 10.0 }),
                ..Style::default()
            },
            Vec::new(),
        )],
    );
    let scene = Scene {
        component: "Row".to_owned(),
        viewport: Viewport::of(20.0, 10.0, ir::Theme::Light),
        root: Some(root),
        unknowns: Vec::new(),
    };
    let laid = solve(&scene, &Measures);
    let image = paint(&scene, &laid, &Blocks, 1.0);
    // Nothing at all, rather than a grey rectangle that would read as content.
    assert_eq!(image.at(5, 5), Some([0, 0, 0, 0]));
}

#[test]
fn a_colour_over_another_mixes_rather_than_replacing_it() {
    let mut image = Image::blank(2, 2, 1.0, "test");
    image.put(0, 0, Colour::new(255, 255, 255, 255));
    image.put(0, 0, Colour::new(0, 0, 0, 128));
    let [red, _, _, alpha] = image.at(0, 0).expect("a pixel");
    assert!((126..=129).contains(&red), "halfway: {red}");
    assert_eq!(alpha, 255);
}

#[test]
fn the_file_is_a_png_any_reader_opens() {
    let scene = card();
    let laid = solve(&scene, &Measures);
    let bytes = to_png(&paint(&scene, &laid, &Blocks, 1.0));
    assert_eq!(
        &bytes[..8],
        &[0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a]
    );
    // The header says how large, and the end is where it says.
    assert_eq!(&bytes[12..16], b"IHDR");
    assert_eq!(
        u32::from_be_bytes([bytes[16], bytes[17], bytes[18], bytes[19]]),
        40
    );
    assert_eq!(
        u32::from_be_bytes([bytes[20], bytes[21], bytes[22], bytes[23]]),
        60
    );
    assert_eq!(&bytes[bytes.len() - 8..bytes.len() - 4], b"IEND");
}

#[test]
fn the_file_reads_back_as_the_picture_that_was_written() {
    // Written by hand, so it is read back by hand: the stored deflate blocks are unwrapped and
    // the rows unfiltered, and every pixel has to match. A check that only looked at the header
    // would pass a file no reader could open.
    let scene = card();
    let laid = solve(&scene, &Measures);
    let image = paint(&scene, &laid, &Blocks, 1.0);
    let bytes = to_png(&image);
    let idat = chunk(&bytes, b"IDAT").expect("the pixels");
    let raw = inflate_stored(&idat);
    let stride = (image.width as usize) * 4;
    for row in 0..image.height as usize {
        let from = row * (stride + 1);
        assert_eq!(raw[from], 0, "every row is written unfiltered");
        assert_eq!(
            &raw[from + 1..from + 1 + stride],
            &image.pixels[row * stride..(row + 1) * stride],
            "row {row}"
        );
    }
}

/// One chunk's body, by name.
fn chunk(bytes: &[u8], name: &[u8; 4]) -> Option<Vec<u8>> {
    let mut at = 8usize;
    while at + 8 <= bytes.len() {
        let length =
            u32::from_be_bytes([bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]]) as usize;
        let here = &bytes[at + 4..at + 8];
        if here == name {
            return Some(bytes[at + 8..at + 8 + length].to_vec());
        }
        at += 12 + length;
    }
    None
}

/// The bytes inside a zlib stream whose blocks are all stored.
fn inflate_stored(zlib: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut at = 2usize;
    loop {
        let last = zlib[at] & 1 == 1;
        let said = u16::from_le_bytes([zlib[at + 1], zlib[at + 2]]);
        let check = u16::from_le_bytes([zlib[at + 3], zlib[at + 4]]);
        assert_eq!(check, !said, "a stored block carries its length twice");
        let length = usize::from(said);
        out.extend_from_slice(&zlib[at + 5..at + 5 + length]);
        at += 5 + length;
        if last {
            break;
        }
    }
    out
}
