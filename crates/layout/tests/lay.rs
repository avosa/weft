//! A resolved scene, laid out.

use layout::{Blocks, Rect, Room, Size, Text, solve};
use preview::scene::{
    Colour, Edges, Measure, Owner, Piece, PieceId, PieceKind, Scene, Semantics, Style, TypeStyle,
    Viewport, Way,
};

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

fn words(id: &str, said: &str) -> Piece {
    piece(
        id,
        PieceKind::Words {
            said: said.to_owned(),
        },
        Style {
            type_style: Some(TypeStyle {
                size: 10.0,
                weight: 400,
                family: None,
                line_height: Some(1.0),
                tracking: None,
            }),
            ..Style::default()
        },
        Vec::new(),
    )
}

fn scene(root: Piece, width: f64) -> Scene {
    Scene {
        component: "Card".to_owned(),
        viewport: Viewport::of(width, 800.0, ir::Theme::Light),
        root: Some(root),
        unknowns: Vec::new(),
    }
}

#[test]
fn a_column_stacks_its_children_with_the_gap_between_them() {
    let root = piece(
        "",
        PieceKind::Stack { way: Way::Down },
        Style {
            gap: Some(4.0),
            ..Style::default()
        },
        vec![
            piece(
                "0",
                PieceKind::Rule,
                Style {
                    height: Some(Measure::Fixed { at: 10.0 }),
                    ..Style::default()
                },
                Vec::new(),
            ),
            piece(
                "1",
                PieceKind::Rule,
                Style {
                    height: Some(Measure::Fixed { at: 20.0 }),
                    ..Style::default()
                },
                Vec::new(),
            ),
        ],
    );
    let laid = solve(&scene(root, 100.0), &Blocks);
    assert_eq!(laid.at(&PieceId("0".to_owned())).unwrap().at.y, 0.0);
    assert_eq!(laid.at(&PieceId("1".to_owned())).unwrap().at.y, 14.0);
    assert_eq!(laid.size.height, 34.0, "ten, a gap of four, and twenty");
}

#[test]
fn a_row_that_wraps_puts_what_does_not_fit_on_the_next_line() {
    let root = piece(
        "",
        PieceKind::Stack { way: Way::Wrap },
        Style {
            gap: Some(4.0),
            ..Style::default()
        },
        vec![
            piece(
                "0",
                PieceKind::Rule,
                Style {
                    width: Some(Measure::Fixed { at: 60.0 }),
                    height: Some(Measure::Fixed { at: 10.0 }),
                    ..Style::default()
                },
                Vec::new(),
            ),
            piece(
                "1",
                PieceKind::Rule,
                Style {
                    width: Some(Measure::Fixed { at: 60.0 }),
                    height: Some(Measure::Fixed { at: 20.0 }),
                    ..Style::default()
                },
                Vec::new(),
            ),
            piece(
                "2",
                PieceKind::Rule,
                Style {
                    width: Some(Measure::Fixed { at: 30.0 }),
                    height: Some(Measure::Fixed { at: 10.0 }),
                    ..Style::default()
                },
                Vec::new(),
            ),
        ],
    );
    let laid = solve(&scene(root, 100.0), &Blocks);
    // The second takes the next line whole, and the third sits beside it with the gap between.
    let at = |id: &str| laid.at(&PieceId(id.to_owned())).unwrap().at;
    assert_eq!(at("0"), Rect::new(0.0, 0.0, 60.0, 10.0));
    assert_eq!(at("1"), Rect::new(0.0, 14.0, 60.0, 20.0));
    assert_eq!(at("2"), Rect::new(64.0, 14.0, 30.0, 10.0));
}

#[test]
fn padding_pulls_everything_inside_it() {
    let root = piece(
        "",
        PieceKind::Stack { way: Way::Down },
        Style {
            padding: Some(Edges::all(8.0)),
            ..Style::default()
        },
        vec![piece(
            "0",
            PieceKind::Rule,
            Style {
                height: Some(Measure::Fixed { at: 10.0 }),
                ..Style::default()
            },
            Vec::new(),
        )],
    );
    let laid = solve(&scene(root, 100.0), &Blocks);
    let inner = laid.at(&PieceId("0".to_owned())).unwrap().at;
    assert_eq!((inner.x, inner.y), (8.0, 8.0));
    assert_eq!(inner.width, 84.0, "a hundred less eight on each side");
    assert_eq!(laid.size.height, 26.0, "ten and eight on each side");
}

#[test]
fn what_fills_takes_what_the_others_leave() {
    let root = piece(
        "",
        PieceKind::Stack { way: Way::Across },
        Style::default(),
        vec![
            piece(
                "0",
                PieceKind::Rule,
                Style {
                    width: Some(Measure::Fixed { at: 30.0 }),
                    ..Style::default()
                },
                Vec::new(),
            ),
            piece("1", PieceKind::Room, Style::default(), Vec::new()),
            piece(
                "2",
                PieceKind::Rule,
                Style {
                    width: Some(Measure::Fixed { at: 20.0 }),
                    ..Style::default()
                },
                Vec::new(),
            ),
        ],
    );
    let laid = solve(&scene(root, 100.0), &Blocks);
    let spare = laid.at(&PieceId("1".to_owned())).unwrap().at;
    assert_eq!(spare.width, 50.0, "a hundred less thirty and twenty");
    assert_eq!(laid.at(&PieceId("2".to_owned())).unwrap().at.x, 80.0);
}

#[test]
fn a_stack_that_already_overflows_gives_the_greedy_nothing_rather_than_a_debt() {
    let root = piece(
        "",
        PieceKind::Stack { way: Way::Across },
        Style::default(),
        vec![
            piece(
                "0",
                PieceKind::Rule,
                Style {
                    width: Some(Measure::Fixed { at: 80.0 }),
                    ..Style::default()
                },
                Vec::new(),
            ),
            piece("1", PieceKind::Room, Style::default(), Vec::new()),
            piece(
                "2",
                PieceKind::Rule,
                Style {
                    width: Some(Measure::Fixed { at: 60.0 }),
                    ..Style::default()
                },
                Vec::new(),
            ),
        ],
    );
    let laid = solve(&scene(root, 100.0), &Blocks);
    let spare = laid.at(&PieceId("1".to_owned())).unwrap().at;
    assert_eq!(spare.width, 0.0, "nothing left over is nothing, never less");
    // And the overflow is still visible: the last piece sits past the edge rather than being
    // quietly clipped, which is what makes a row that does not fit findable.
    let last = laid.at(&PieceId("2".to_owned())).unwrap().at;
    assert!(last.right() > 100.0, "{last:?}");
}

#[test]
fn a_size_a_component_stated_wins_over_what_is_inside_it() {
    let root = piece(
        "",
        PieceKind::Stack { way: Way::Down },
        Style {
            height: Some(Measure::Fixed { at: 12.0 }),
            ..Style::default()
        },
        vec![words("0", "a line far taller than twelve points would be")],
    );
    let laid = solve(&scene(root, 100.0), &Blocks);
    assert_eq!(laid.size.height, 12.0);
}

#[test]
fn a_picture_and_an_adapter_are_measured_by_whoever_owns_them_and_say_so() {
    let root = piece(
        "",
        PieceKind::Stack { way: Way::Down },
        Style::default(),
        vec![
            piece(
                "0",
                PieceKind::Picture { from: None },
                Style::default(),
                Vec::new(),
            ),
            piece(
                "1",
                PieceKind::Adapted {
                    called: "Avatar".to_owned(),
                },
                Style::default(),
                Vec::new(),
            ),
        ],
    );
    let laid = solve(&scene(root, 100.0), &Blocks);
    let said: Vec<&str> = laid.elsewhere().map(|placed| placed.id.as_str()).collect();
    assert!(said.contains(&"0"), "{said:?}");
    assert!(said.contains(&"1"), "{said:?}");
}

#[test]
fn the_report_says_which_measurer_gave_the_numbers() {
    let laid = solve(&scene(words("", "hello"), 100.0), &Blocks);
    assert_eq!(laid.measurer, "blocks");
}

#[test]
fn the_same_scene_lands_in_the_same_place_every_time() {
    let build = || {
        piece(
            "",
            PieceKind::Stack { way: Way::Down },
            Style {
                gap: Some(3.0),
                padding: Some(Edges::all(5.0)),
                ground: Some(Colour::new(1, 2, 3, 255)),
                ..Style::default()
            },
            vec![words("0", "one"), words("1", "two"), words("2", "three")],
        )
    };
    let once = solve(&scene(build(), 120.0), &Blocks);
    let twice = solve(&scene(build(), 120.0), &Blocks);
    assert_eq!(once, twice);
}

#[test]
fn words_wrap_into_the_room_they_are_given() {
    let short = Blocks.measure(
        "a line of words",
        &Style {
            type_style: Some(TypeStyle {
                size: 10.0,
                weight: 400,
                family: None,
                line_height: Some(1.0),
                tracking: None,
            }),
            ..Style::default()
        },
        Some(1000.0),
    );
    let narrow = Blocks.measure(
        "a line of words",
        &Style {
            type_style: Some(TypeStyle {
                size: 10.0,
                weight: 400,
                family: None,
                line_height: Some(1.0),
                tracking: None,
            }),
            ..Style::default()
        },
        Some(30.0),
    );
    assert_eq!(short.height, 10.0, "one line");
    assert!(narrow.height > short.height, "{narrow:?}");
    assert!(narrow.width <= 30.0, "{narrow:?}");
}

#[test]
fn a_rectangle_knows_what_it_holds_and_what_it_shares() {
    let outer = Rect::new(0.0, 0.0, 100.0, 50.0);
    assert!(outer.holds(&Rect::new(10.0, 10.0, 10.0, 10.0)));
    assert!(!outer.holds(&Rect::new(95.0, 10.0, 10.0, 10.0)));
    assert_eq!(
        outer.shared(&Rect::new(90.0, 0.0, 30.0, 10.0)),
        Some(Rect::new(90.0, 0.0, 10.0, 10.0))
    );
    assert_eq!(outer.shared(&Rect::new(200.0, 0.0, 10.0, 10.0)), None);
}

#[test]
fn room_with_no_ceiling_lets_a_column_be_as_long_as_it_is() {
    let open = Room::open();
    assert_eq!(open.width, None);
    assert_eq!(Room::across(44.0).height, None);
    assert_eq!(Size::none(), Size::new(0.0, 0.0));
}
