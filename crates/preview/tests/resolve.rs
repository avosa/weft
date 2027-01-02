//! A component read by the one compiler, resolved with values into a scene.

use diag::{Color, Report};
use preview::given::{Fixture, Given};
use preview::scene::{Owner, PieceKind, Viewport, Way};
use preview::{Against, resolve};

const TOKENS: &str = r##"{
  "color": { "$type": "color", "ink": { "$value": "#1c1c1e" },
             "surface": { "$value": "#ffffff" } },
  "space": { "$type": "dimension", "sm": { "$value": "8px" }, "md": { "$value": "12px" } },
  "type": { "$type": "typography", "body": { "$value": { "fontSize": "17px", "fontWeight": 400 } } }
}"##;

fn tokens() -> tokens::TokenSet {
    let mut set = tokens::TokenSet::new();
    let mut problems = Vec::new();
    set.absorb(
        &tokens::Layer::base("weft/tokens.json"),
        TOKENS,
        &mut problems,
    );
    assert!(problems.is_empty(), "{problems:?}");
    set
}

fn read(source: &str) -> ir::Component {
    let mut report = Report::new();
    let path = std::path::Path::new("weft/components/Card.ui.vue");
    let mut component = read_vue::read(path, source, &mut report)
        .unwrap_or_else(|| panic!("{}", report.render(Color::Never, false)));
    let adapters = pass::Adapters::new();
    let set = tokens();
    assert!(
        pass::run(&mut component, &adapters, &set, &[], &mut report),
        "{}",
        report.render(Color::Never, false)
    );
    component
}

fn scene(source: &str, fixture: &Fixture) -> preview::Scene {
    let component = read(source);
    let set = tokens();
    let adapters = pass::Adapters::new();
    resolve(
        &component,
        &Against {
            tokens: &set,
            adapters: &adapters,
            siblings: &[],
            fixture,
            viewport: Viewport::of(390.0, 844.0, ir::Theme::Light),
            moment: None,
        },
    )
}

const SAID: &str = r#"<script setup lang="ts">
const props = defineProps<{ who: string; said: string; loud: boolean }>()
</script>

<template>
  <VStack :spacing="space.sm" :padding="space.md" :background="color.surface">
    <Text v-if="loud" :type="type.body" :foreground="color.ink">{{ who }}</Text>
    <Text v-else :type="type.body" :foreground="color.ink">{{ said }}</Text>
  </VStack>
</template>
"#;

#[test]
fn a_condition_draws_the_branch_the_values_satisfy() {
    let fixture = Fixture::new()
        .with("who", Given::Text("Ada".to_owned()))
        .with("said", Given::Text("hello".to_owned()))
        .with("loud", Given::Bool(true));
    let scene = scene(SAID, &fixture);
    let root = scene.root.as_ref().expect("a root");
    assert!(matches!(root.kind, PieceKind::Stack { way: Way::Down }));
    assert_eq!(root.style.gap, Some(8.0));
    assert_eq!(root.style.padding.map(|edges| edges.top), Some(12.0));
    let words: Vec<&str> = scene
        .pieces()
        .filter_map(|piece| match &piece.kind {
            PieceKind::Words { said } => Some(said.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(words, vec!["Ada"], "the loud branch, and only it");
    assert!(scene.unknowns.is_empty(), "{:?}", scene.unknowns);
}

#[test]
fn the_other_branch_draws_when_the_values_say_so() {
    let fixture = Fixture::new()
        .with("who", Given::Text("Ada".to_owned()))
        .with("said", Given::Text("hello".to_owned()))
        .with("loud", Given::Bool(false));
    let scene = scene(SAID, &fixture);
    let words: Vec<&str> = scene
        .pieces()
        .filter_map(|piece| match &piece.kind {
            PieceKind::Words { said } => Some(said.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(words, vec!["hello"]);
}

#[test]
fn a_value_nothing_was_given_for_is_an_unknown_and_never_a_guess() {
    // Nothing says whether it is loud, so the condition cannot be read and the scene says that
    // rather than drawing whichever branch would look plausible.
    let scene = scene(SAID, &Fixture::new());
    assert!(scene.root.is_some(), "the stack itself still draws");
    assert_eq!(scene.unknowns.len(), 1, "{:?}", scene.unknowns);
    assert!(
        scene.unknowns[0].said.contains("condition"),
        "{}",
        scene.unknowns[0].said
    );
    assert!(
        !scene
            .pieces()
            .any(|piece| matches!(&piece.kind, PieceKind::Words { .. })),
        "nothing is drawn where nothing is known"
    );
}

const EACH: &str = r#"<script setup lang="ts">
const props = defineProps<{ names: string[] }>()
</script>

<template>
  <VStack :spacing="space.sm">
    <Text v-for="(name, at) in names" :key="at" :type="type.body" :foreground="color.ink">{{ name }}</Text>
  </VStack>
</template>
"#;

#[test]
fn a_loop_draws_one_piece_for_each_item_it_is_given() {
    let fixture = Fixture::new().with(
        "names",
        Given::List(vec![
            Given::Text("Ada".to_owned()),
            Given::Text("Grace".to_owned()),
            Given::Text("Ida".to_owned()),
        ]),
    );
    let scene = scene(EACH, &fixture);
    let words: Vec<&str> = scene
        .pieces()
        .filter_map(|piece| match &piece.kind {
            PieceKind::Words { said } => Some(said.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(words, vec!["Ada", "Grace", "Ida"]);
}

#[test]
fn every_piece_keeps_an_identity_that_says_where_it_sits() {
    let fixture = Fixture::new().with(
        "names",
        Given::List(vec![
            Given::Text("Ada".to_owned()),
            Given::Text("Grace".to_owned()),
        ]),
    );
    let scene = scene(EACH, &fixture);
    let ids: Vec<&str> = scene.pieces().map(|piece| piece.id.as_str()).collect();
    // A loop's items are children of whatever holds the loop, as they are on every target: the
    // loop itself is not a piece, so nothing is drawn for it and nothing is counted for it.
    assert_eq!(ids, vec!["root", "0", "1"]);
    // And the same component with the same values resolves to the same names, which is what lets
    // two scenes be compared piece by piece.
    let again = scene_again(&fixture);
    let theirs: Vec<&str> = again.pieces().map(|piece| piece.id.as_str()).collect();
    assert_eq!(ids, theirs);
}

fn scene_again(fixture: &Fixture) -> preview::Scene {
    scene(EACH, fixture)
}

#[test]
fn a_colour_and_a_type_arrive_resolved_rather_than_as_a_token() {
    let fixture = Fixture::new()
        .with("who", Given::Text("Ada".to_owned()))
        .with("said", Given::Text("hello".to_owned()))
        .with("loud", Given::Bool(true));
    let scene = scene(SAID, &fixture);
    let root = scene.root.as_ref().expect("a root");
    let ground = root.style.ground.expect("a ground");
    assert_eq!((ground.red, ground.green, ground.blue), (255, 255, 255));
    let words = scene
        .pieces()
        .find(|piece| matches!(&piece.kind, PieceKind::Words { .. }))
        .expect("the words");
    let set = words.style.type_style.as_ref().expect("a type style");
    assert_eq!(set.size, 17.0);
    assert_eq!(set.weight, 400);
    let ink = words.style.ink.expect("ink");
    assert_eq!((ink.red, ink.green, ink.blue), (28, 28, 30));
}

#[test]
fn every_piece_says_who_owns_what_it_draws() {
    let fixture = Fixture::new()
        .with("who", Given::Text("Ada".to_owned()))
        .with("said", Given::Text("hello".to_owned()))
        .with("loud", Given::Bool(true));
    let scene = scene(SAID, &fixture);
    assert!(
        scene.pieces().all(|piece| piece.owner == Owner::Weft),
        "a component of primitives is Weft's throughout"
    );
}
