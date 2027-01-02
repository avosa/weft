//! What a look at a component finds, and what it says it could not reach.

use layout::{Blocks, solve};
use preview::scene::{
    Colour, Edges, Measure, Owner, Piece, PieceId, PieceKind, Scene, Semantics, Style, TypeStyle,
    Unknown, Viewport, Way,
};
use verify::{Provenance, Weight, look};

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

fn scene(root: Piece, width: f64) -> Scene {
    Scene {
        component: "Card".to_owned(),
        viewport: Viewport::of(width, 400.0, ir::Theme::Light),
        root: Some(root),
        unknowns: Vec::new(),
    }
}

fn looked(scene: Scene) -> verify::Looked {
    let laid = solve(&scene, &Blocks);
    look(
        scene,
        laid,
        Provenance::synthetic("blocks", Some("blocks".to_owned())),
    )
}

#[test]
fn a_row_wider_than_what_holds_it_is_found_and_measured() {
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
            piece(
                "1",
                PieceKind::Rule,
                Style {
                    width: Some(Measure::Fixed { at: 60.0 }),
                    ..Style::default()
                },
                Vec::new(),
            ),
        ],
    );
    let found = looked(scene(root, 100.0));
    let over: Vec<_> = found
        .report
        .findings
        .iter()
        .filter(|finding| finding.kind == "overflow")
        .collect();
    assert_eq!(over.len(), 1, "{:?}", found.report.findings);
    assert_eq!(over[0].weight, Weight::Broken);
    let measured = over[0].measured.as_ref().expect("the numbers");
    assert_eq!(measured.found, 140.0);
    assert_eq!(measured.wanted, Some(100.0));
    assert_eq!(measured.units, "points");
    assert!(found.report.broken());
}

#[test]
fn a_control_smaller_than_a_finger_is_found() {
    let root = piece(
        "",
        PieceKind::Stack { way: Way::Down },
        Style::default(),
        vec![piece(
            "0",
            PieceKind::Control,
            Style {
                width: Some(Measure::Fixed { at: 20.0 }),
                height: Some(Measure::Fixed { at: 20.0 }),
                ..Style::default()
            },
            vec![piece(
                "0.0",
                PieceKind::Words {
                    said: "ok".to_owned(),
                },
                Style::default(),
                Vec::new(),
            )],
        )],
    );
    let found = looked(scene(root, 100.0));
    let small: Vec<_> = found
        .report
        .findings
        .iter()
        .filter(|finding| finding.kind == "target")
        .collect();
    assert_eq!(small.len(), 1, "{:?}", found.report.findings);
    assert_eq!(small[0].measured.as_ref().unwrap().found, 20.0);
}

#[test]
fn words_too_close_to_what_is_behind_them_are_found() {
    let root = piece(
        "",
        PieceKind::Stack { way: Way::Down },
        Style {
            ground: Some(Colour::new(255, 255, 255, 255)),
            ..Style::default()
        },
        vec![piece(
            "0",
            PieceKind::Words {
                said: "faint".to_owned(),
            },
            Style {
                ink: Some(Colour::new(200, 200, 200, 255)),
                type_style: Some(TypeStyle {
                    size: 13.0,
                    weight: 400,
                    family: None,
                    line_height: Some(1.2),
                    tracking: None,
                }),
                ..Style::default()
            },
            Vec::new(),
        )],
    );
    let found = looked(scene(root, 100.0));
    let faint: Vec<_> = found
        .report
        .findings
        .iter()
        .filter(|finding| finding.kind == "contrast")
        .collect();
    assert_eq!(faint.len(), 1, "{:?}", found.report.findings);
    assert!(faint[0].said.contains("to 1"), "{}", faint[0].said);
}

#[test]
fn words_that_stand_out_plainly_are_not_found() {
    let root = piece(
        "",
        PieceKind::Stack { way: Way::Down },
        Style {
            ground: Some(Colour::new(255, 255, 255, 255)),
            ..Style::default()
        },
        vec![piece(
            "0",
            PieceKind::Words {
                said: "plain".to_owned(),
            },
            Style {
                ink: Some(Colour::new(28, 28, 30, 255)),
                type_style: Some(TypeStyle {
                    size: 13.0,
                    weight: 400,
                    family: None,
                    line_height: Some(1.2),
                    tracking: None,
                }),
                ..Style::default()
            },
            Vec::new(),
        )],
    );
    let found = looked(scene(root, 100.0));
    assert!(
        !found
            .report
            .findings
            .iter()
            .any(|finding| finding.kind == "contrast"),
        "{:?}",
        found.report.findings
    );
}

#[test]
fn a_control_that_says_nothing_at_all_is_found() {
    let root = piece(
        "",
        PieceKind::Stack { way: Way::Down },
        Style::default(),
        vec![piece(
            "0",
            PieceKind::Control,
            Style {
                width: Some(Measure::Fixed { at: 44.0 }),
                height: Some(Measure::Fixed { at: 44.0 }),
                ..Style::default()
            },
            Vec::new(),
        )],
    );
    let found = looked(scene(root, 100.0));
    let quiet: Vec<_> = found
        .report
        .findings
        .iter()
        .filter(|finding| finding.kind == "unnamed")
        .collect();
    assert_eq!(quiet.len(), 1, "{:?}", found.report.findings);
    assert_eq!(quiet[0].weight, Weight::Broken);
}

#[test]
fn a_control_holding_words_says_what_it_is_by_holding_them() {
    let root = piece(
        "",
        PieceKind::Stack { way: Way::Down },
        Style::default(),
        vec![piece(
            "0",
            PieceKind::Control,
            Style {
                width: Some(Measure::Fixed { at: 44.0 }),
                height: Some(Measure::Fixed { at: 44.0 }),
                ..Style::default()
            },
            vec![piece(
                "0.0",
                PieceKind::Words {
                    said: "send".to_owned(),
                },
                Style::default(),
                Vec::new(),
            )],
        )],
    );
    let found = looked(scene(root, 100.0));
    assert!(
        !found
            .report
            .findings
            .iter()
            .any(|finding| finding.kind == "unnamed"),
        "{:?}",
        found.report.findings
    );
}

#[test]
fn what_could_not_be_reached_is_said_rather_than_passed_over() {
    let mut scene = scene(
        piece(
            "",
            PieceKind::Stack { way: Way::Down },
            Style::default(),
            vec![Piece {
                id: PieceId("0".to_owned()),
                kind: PieceKind::Adapted {
                    called: "Avatar".to_owned(),
                },
                owner: Owner::App,
                style: Style::default(),
                says: Semantics::default(),
                at: diag::Span::default(),
                children: Vec::new(),
                over: 0,
            }],
        ),
        100.0,
    );
    scene.unknowns.push(Unknown {
        piece: PieceId("0".to_owned()),
        said: "a condition reads a value nothing was given for".to_owned(),
        at: diag::Span::default(),
    });
    let found = looked(scene);
    assert!(
        found.report.uncovered.len() >= 2,
        "{:?}",
        found.report.uncovered
    );
    assert!(
        found
            .report
            .uncovered
            .iter()
            .any(|gap| gap.why.contains("the application draws it")),
        "{:?}",
        found.report.uncovered
    );
    assert!(
        found
            .report
            .uncovered
            .iter()
            .any(|gap| gap.why.contains("nothing was given for")),
        "{:?}",
        found.report.uncovered
    );
}

#[test]
fn a_control_the_application_sizes_is_not_called_small_on_a_guess() {
    let root = piece(
        "",
        PieceKind::Stack { way: Way::Down },
        Style::default(),
        vec![Piece {
            id: PieceId("0".to_owned()),
            kind: PieceKind::Control,
            owner: Owner::Weft,
            style: Style::default(),
            says: Semantics {
                label: Some("open".to_owned()),
                ..Semantics::default()
            },
            at: diag::Span::default(),
            over: 0,
            children: vec![piece(
                "0.0",
                PieceKind::Adapted {
                    called: "Avatar".to_owned(),
                },
                Style::default(),
                Vec::new(),
            )],
        }],
    );
    let found = looked(scene(root, 100.0));
    assert!(
        !found
            .report
            .findings
            .iter()
            .any(|finding| finding.kind == "target"),
        "{:?}",
        found.report.findings
    );
    assert!(
        found.report.uncovered.iter().any(|gap| gap
            .why
            .contains("the application's rather than this solver's")),
        "{:?}",
        found.report.uncovered
    );
}

#[test]
fn a_report_says_where_its_numbers_came_from() {
    let found = looked(scene(
        piece(
            "",
            PieceKind::Stack { way: Way::Down },
            Style::default(),
            Vec::new(),
        ),
        100.0,
    ));
    assert_eq!(found.report.provenance.measurer, "blocks");
    assert_eq!(found.report.provenance.painter.as_deref(), Some("blocks"));
    assert!(
        !found.report.provenance.native,
        "nothing here is a platform's"
    );
}

#[test]
fn the_worst_is_said_first() {
    let root = piece(
        "",
        PieceKind::Stack { way: Way::Across },
        Style {
            padding: Some(Edges::all(0.0)),
            ..Style::default()
        },
        vec![
            // A small control: worth knowing.
            piece(
                "0",
                PieceKind::Control,
                Style {
                    width: Some(Measure::Fixed { at: 20.0 }),
                    height: Some(Measure::Fixed { at: 20.0 }),
                    ..Style::default()
                },
                vec![piece(
                    "0.0",
                    PieceKind::Words {
                        said: "a".to_owned(),
                    },
                    Style::default(),
                    Vec::new(),
                )],
            ),
            // One that runs off the edge: worse.
            piece(
                "1",
                PieceKind::Rule,
                Style {
                    width: Some(Measure::Fixed { at: 200.0 }),
                    ..Style::default()
                },
                Vec::new(),
            ),
        ],
    );
    let found = looked(scene(root, 100.0));
    assert_eq!(
        found.report.findings.first().map(|f| f.kind.as_str()),
        Some("overflow")
    );
}
