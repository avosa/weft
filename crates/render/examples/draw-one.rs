//! Paint one scene and write it, so a person can look at what a machine says is a PNG.

use preview::scene::{
    Colour, Edges, Owner, Piece, PieceId, PieceKind, Scene, Semantics, Style, TypeStyle, Viewport,
    Way,
};

fn main() {
    let words = Piece {
        id: PieceId::root().child(0),
        kind: PieceKind::Words {
            said: "hello from weft".to_owned(),
        },
        owner: Owner::Weft,
        style: Style {
            ink: Some(Colour::new(74, 63, 191, 255)),
            type_style: Some(TypeStyle {
                size: 17.0,
                weight: 600,
                family: None,
                line_height: Some(1.3),
                tracking: None,
            }),
            ..Style::default()
        },
        says: Semantics::default(),
        at: diag::Span::default(),
        over: 0,
        children: Vec::new(),
    };
    let root = Piece {
        id: PieceId::root(),
        kind: PieceKind::Stack { way: Way::Down },
        owner: Owner::Weft,
        style: Style {
            padding: Some(Edges::all(12.0)),
            ground: Some(Colour::new(238, 235, 251, 255)),
            corner: Some(16.0),
            ..Style::default()
        },
        says: Semantics::default(),
        at: diag::Span::default(),
        over: 0,
        children: vec![words],
    };
    let scene = Scene {
        component: "Hello".to_owned(),
        viewport: Viewport::of(200.0, 60.0, ir::Theme::Light),
        root: Some(root),
        unknowns: Vec::new(),
    };
    let laid = layout::solve(&scene, &layout::Blocks);
    let image = render::paint(&scene, &laid, &render::Blocks, 2.0);
    let where_to = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "one.png".to_owned());
    std::fs::write(&where_to, render::to_png(&image)).expect("write the file");
    println!(
        "{where_to}: {}x{} drawn by {}",
        image.width, image.height, image.drawn_by
    );
}
