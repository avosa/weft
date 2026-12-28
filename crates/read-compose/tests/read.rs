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

/// The toolkit a platform arranges with is written per target, so carrying one of its imports
/// across put an `androidx` line at the top of a Swift file that could never compile. What a
/// component does carry is the application's own model types.
#[test]
fn only_the_applications_own_types_are_carried() {
    let component = read_named(
        "Seat",
        "import androidx.compose.foundation.layout.Row\n\
         import androidx.compose.ui.Modifier\n\
         import kotlin.math.roundToInt\n\
         import com.myzonerocks.mobile.core.model.Post\n\
         @Composable\n\
         fun Seat(post: Post) {\n\
             Row {\n\
                 Text(text = post.id)\n\
             }\n\
         }\n",
    );
    let carried: Vec<&str> = component
        .imports
        .iter()
        .map(|import| import.name.as_str())
        .collect();
    assert_eq!(carried, ["Post"]);
}

/// A `for` statement is the same walk a `forEach` is. Read as a call it came out as the loop
/// variable applied to nothing, so the body it drew was lost.
#[test]
fn a_counted_loop_written_as_a_statement_is_a_walk() {
    let component = read_named(
        "Bars",
        "@Composable\n\
         fun Bars(count: Int) {\n\
             Row {\n\
                 for (segment in 0 until count) {\n\
                     Text(text = \"hi\")\n\
                 }\n\
             }\n\
         }\n",
    );
    let Some(Node::Each {
        item, key, body, ..
    }) = shape::each(&component.body)
    else {
        panic!("a loop, not {:?}", component.body)
    };
    assert_eq!(item, "segment");
    assert_eq!(shape::binding(key), Some(Binding::LoopItem));
    let Node::Element { element } = body.as_ref() else {
        panic!("the body it draws, not {body:?}")
    };
    assert_eq!(element.kind.primitive(), Some(Primitive::Text));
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

/// Compose names the room the device takes at an edge in a modifier of its own. It means padding
/// by that edge's inset, so it has to read as exactly what the long form reads as — otherwise the
/// same screen says two different things depending on which spelling its author reached for.
#[test]
fn the_shorthand_for_an_edge_reads_as_the_edge() {
    let shorthand = read_named(
        "Edge",
        r"
@Composable
fun Edge(said: String) {
    Column(modifier = Modifier.statusBarsPadding().navigationBarsPadding()) {
        Text(said)
    }
}
",
    );
    let written = read_named(
        "Edge",
        r"
@Composable
fun Edge(said: String) {
    Column(modifier = Modifier.padding(top = weftSafeTop).padding(bottom = weftSafeBottom)) {
        Text(said)
    }
}
",
    );
    // Each spelling sits at a different place in its file, so what is compared is what the two
    // say, not where they were written.
    assert_eq!(said(&shorthand), said(&written));
}

/// Every attribute of the outermost element, by name and by what it is set to.
fn said(component: &ir::Component) -> Vec<(String, String)> {
    let Node::Element { element } = &component.body else {
        panic!("the body is not an element");
    };
    element
        .attributes
        .iter()
        .map(|attribute| {
            let value = attribute
                .value
                .at(ir::WidthClass::Compact)
                .map(|value| match value {
                    Value::Expr { expr } => expr.to_string(),
                    other => format!("{other:?}"),
                })
                .unwrap_or_default();
            (attribute.name.clone(), value)
        })
        .collect()
}

/// Kotlin lets a value be called `open`, and its compiler takes it. The grammar Weft reads with
/// takes the modifier first and then cannot read the rest of the file, so the only useful thing
/// Weft can say is which word did it — not "could not be parsed", which sends somebody looking
/// for a mistake that is not in their code.
#[test]
fn a_name_the_grammar_takes_for_a_keyword_is_named() {
    let mut report = diag::Report::default();
    let read = read_compose::read(
        Path::new("Linked.ui.kt"),
        r"
@Composable
fun Linked(label: String, open: ((String) -> Unit)?) {
    Button(onClick = { open?.invoke(label) }) {
        Text(label)
    }
}
",
        &mut report,
    );
    assert!(read.is_none());
    let said = format!("{report:?}");
    assert!(said.contains("open"), "{said}");
    assert!(said.contains("modifier"), "{said}");
}

/// A modifier doing its real job is not a misread name, even in a file the grammar gave up on.
#[test]
fn a_real_modifier_is_not_reported_as_a_name() {
    let mut report = diag::Report::default();
    let read = read_compose::read(
        Path::new("Held.ui.kt"),
        r"
data class Held(val label: String)

@Composable
fun Held(held: Held, open: ((String) -> Unit)?) {
    Button(onClick = { open?.invoke(held.label) }) {
        Text(held.label)
    }
}
",
        &mut report,
    );
    assert!(read.is_none());
    let said = format!("{report:?}");
    assert!(!said.contains("`data`"), "{said}");
}
