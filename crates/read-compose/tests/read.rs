//! Reading whole Compose components, which is what a build actually does.

mod shape;

use std::path::Path;

use ir::{Binding, Node, Primitive, Type, Value};

const ROSTER: &str = r#"
@Composable
fun Roster(
    names: List<String>,
    onPick: (String) -> Unit,
) {
    var open by remember { mutableStateOf(false) }
    Column(verticalArrangement = Arrangement.spacedBy(WeftSpace.sm)) {
        if (names.size == 0) {
            Text("None yet")
        } else {
            LazyColumn {
                items(names, key = { it }) { name ->
                    Button(
                        onClick = { onPick(name) },
                        modifier = Modifier.semantics { contentDescription = name },
                    ) {
                        Text(name)
                    }
                }
            }
        }
    }
}
"#;

/// Read a component, failing with whatever the reader reported.
fn read(source: &str) -> ir::Component {
    read_named("Roster", source)
}

/// Read a component whose function is called `name`, which its file has to match.
fn read_named(name: &str, source: &str) -> ir::Component {
    let mut report = diag::Report::new();
    let path = std::path::PathBuf::from(format!("{name}.ui.kt"));
    let component = read_compose::read(&path, source, &mut report);
    assert!(
        !report.has_errors(),
        "{}",
        report.render(diag::Color::Never, false)
    );
    component.expect("a component")
}

#[test]
fn reads_the_signature() {
    let component = read(ROSTER);
    assert_eq!(component.name, "Roster");
    assert_eq!(component.props.len(), 1);
    assert_eq!(component.props[0].name, "names");
    assert_eq!(component.props[0].ty, Type::list(Type::Text));
    assert_eq!(component.state.len(), 1);
    assert_eq!(component.state[0].name, "open");
    assert_eq!(component.events.len(), 1);
    assert_eq!(component.events[0].name, "pick");
}

#[test]
fn a_loop_binds_its_item_everywhere_in_its_body() {
    let component = read(ROSTER);
    let Some(Node::Each {
        item,
        key,
        list,
        body,
        ..
    }) = shape::each(&component.body)
    else {
        panic!("a loop")
    };
    assert_eq!(item, "name");
    assert_eq!(shape::binding(key), Some(Binding::LoopItem));
    assert_eq!(shape::binding(list), Some(Binding::Prop));

    let Node::Element { element } = body.as_ref() else {
        panic!("a button, not {body:?}")
    };
    assert_eq!(element.kind.primitive(), Some(Primitive::Button));
    assert_eq!(
        element.children.len(),
        1,
        "a lambda's parameters are not a view"
    );
    let label = element.a11y.label.as_ref().expect("a label");
    let Value::Expr { expr } = label else {
        panic!("an expression")
    };
    assert_eq!(shape::binding(expr), Some(Binding::LoopItem));
    assert_eq!(element.handlers.len(), 1);
    assert_eq!(element.handlers[0].event, "tap");
}

#[test]
fn a_conditional_keeps_its_fallback() {
    let component = read(ROSTER);
    let Node::Element { element } = &component.body else {
        panic!("a stack")
    };
    let Some(Node::Conditional {
        branches, fallback, ..
    }) = element.children.first()
    else {
        panic!("a conditional, not {:?}", element.children.first())
    };
    assert_eq!(branches.len(), 1);
    assert!(fallback.is_some(), "the else arm is the list");
}

const PANEL: &str = "
@Composable
fun Panel(title: String) {
    Column(
        verticalArrangement = Arrangement.spacedBy(
            weftWidth.pick(compact = WeftSpace.sm, expanded = WeftSpace.lg)
        ),
    ) {
        when (weftWindowWidth) {
            WeftWidthClass.Compact, WeftWidthClass.Medium -> {
                Text(title)
            }
            WeftWidthClass.Expanded, WeftWidthClass.Large, WeftWidthClass.Xlarge -> {
                Text(title, style = WeftType.headline)
            }
        }
    }
}
";

#[test]
fn a_value_per_width_class_reads_as_one_attribute() {
    let component = read_named("Panel", PANEL);
    let Node::Element { element } = &component.body else {
        panic!("a stack")
    };
    let spacing = element.attribute("spacing").expect("the spacing");
    assert!(!spacing.is_uniform(), "{spacing:?}");
    assert_eq!(
        spacing.at(ir::WidthClass::Expanded).and_then(Value::token),
        Some(&ir::TokenRef::new(ir::TokenKind::Dimension, "lg"))
    );
    // A class between two written ones inherits the smaller.
    assert_eq!(
        spacing.at(ir::WidthClass::Medium).and_then(Value::token),
        Some(&ir::TokenRef::new(ir::TokenKind::Dimension, "sm"))
    );
}

#[test]
fn a_grouped_branch_belongs_to_the_class_it_begins_at() {
    let component = read_named("Panel", PANEL);
    let Node::Element { element } = &component.body else {
        panic!("a stack")
    };
    let Some(Node::Adaptive {
        arms, by_window, ..
    }) = element.children.first()
    else {
        panic!("an adaptive node, not {:?}", element.children.first())
    };
    assert!(by_window, "`weftWindowWidth` is the window, not the parent");
    let written: Vec<ir::WidthClass> = arms.classes().collect();
    assert_eq!(
        written,
        vec![ir::WidthClass::Compact, ir::WidthClass::Expanded]
    );
}

#[test]
fn a_when_on_something_else_says_what_a_when_is_for() {
    let mut report = diag::Report::new();
    let source = PANEL.replace("weftWindowWidth", "someOtherThing");
    let component = read_compose::read(Path::new("Panel.ui.kt"), &source, &mut report);
    assert!(component.is_none());
    let rendered = report.render(diag::Color::Never, false);
    assert!(rendered.contains("weftWidth"), "{rendered}");
}

#[test]
fn a_comment_is_not_a_view() {
    let component = read_named(
        "Panel",
        "
/** What this panel is for. */
@Composable
fun Panel(title: String) {
    // The stack.
    Column(verticalArrangement = Arrangement.spacedBy(WeftSpace.sm)) {
        /* The title. */
        Text(title, style = WeftType.headline)
    }
}
",
    );
    assert_eq!(component.doc.as_deref(), Some("What this panel is for."));
    let Node::Element { element } = &component.body else {
        panic!("a stack")
    };
    assert_eq!(element.children.len(), 1, "a comment draws nothing");
}
