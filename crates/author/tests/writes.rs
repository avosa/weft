//! What each writer puts on the page, for the details a round trip cannot see.

use diag::Span;
use ir::{
    Action, Attribute, Component, Element, Expr, Handler, Language, Node, Primitive, Prop,
    Responsive, TextPart, TokenKind, TokenRef, Type, Value, Width,
};

/// A component with one of everything a writer has to spell.
fn component() -> Component {
    let mut text = Element::primitive(Primitive::Text, Span::ZERO);
    text.children.push(Node::Text {
        parts: vec![
            TextPart::Literal {
                text: "Hello ".to_owned(),
            },
            TextPart::Interpolation {
                expr: Expr::name("title", Span::ZERO),
            },
        ],
        span: Span::ZERO,
    });
    text.attributes.push(Attribute::uniform(
        "type",
        Value::Token {
            token: TokenRef::new(TokenKind::Typography, "headline"),
        },
        Span::ZERO,
    ));

    let mut button = Element::primitive(Primitive::Button, Span::ZERO);
    button.handlers.push(Handler {
        event: "tap".to_owned(),
        action: Action::Emit {
            event: "open".to_owned(),
            args: Vec::new(),
        },
        span: Span::ZERO,
    });
    button.a11y.label = Some(Value::Expr {
        expr: Expr::Text {
            value: "Open".to_owned(),
            span: Span::ZERO,
        },
    });
    button.children.push(Node::element(text));

    let mut root = Element::primitive(Primitive::VStack, Span::ZERO);
    root.attributes.push(Attribute::uniform(
        "width",
        Value::Width { width: Width::Fill },
        Span::ZERO,
    ));
    root.attributes.push(Attribute {
        name: "padding".to_owned(),
        value: Responsive::from_classes([
            (
                ir::WidthClass::Compact,
                Value::Token {
                    token: TokenRef::new(TokenKind::Dimension, "sm"),
                },
            ),
            (
                ir::WidthClass::Expanded,
                Value::Token {
                    token: TokenRef::new(TokenKind::Dimension, "lg"),
                },
            ),
        ]),
        span: Span::ZERO,
    });
    root.children.push(Node::element(button));

    Component {
        name: "Card".to_owned(),
        language: Language::known(Language::VUE),
        source: "Card.ui.vue".into(),
        doc: None,
        imports: Vec::new(),
        props: vec![Prop {
            name: "title".to_owned(),
            ty: Type::Text,
            default: None,
            doc: None,
            span: Span::ZERO,
        }],
        events: Vec::new(),
        state: Vec::new(),
        computed: Vec::new(),
        body: Node::element(root),
        fixed_layout: false,
    }
}

/// Write the component in one language.
fn written(language: &'static str) -> String {
    author::write(&component(), &Language::known(language)).expect("written")
}

#[test]
fn vue_writes_a_value_per_width_class_as_an_object() {
    let text = written(Language::VUE);
    assert!(
        text.contains(":padding=\"{ compact: space.sm, expanded: space.lg }\""),
        "{text}"
    );
    assert!(text.contains("width=\"fill\""), "{text}");
    assert!(text.contains("a11y-label=\"Open\""), "{text}");
    assert!(text.contains("{{ title }}"), "{text}");
}

#[test]
fn swift_writes_the_children_of_a_control_as_its_label() {
    let text = written(Language::SWIFT);
    assert!(text.contains("Button(action: onOpen, label: {"), "{text}");
    assert!(text.contains(".frame(maxWidth: .infinity)"), "{text}");
    assert!(text.contains(".accessibilityLabel(\"Open\")"), "{text}");
    // Interpolation inside a literal is Swift's own spelling.
    assert!(text.contains("Text(\"Hello \\(title)\")"), "{text}");
}

#[test]
fn compose_writes_the_label_into_the_semantics_block() {
    let text = written(Language::COMPOSE);
    assert!(
        text.contains("modifier = Modifier.semantics { contentDescription = \"Open\" }"),
        "{text}"
    );
    assert!(text.contains(".fillMaxWidth()"), "{text}");
    assert!(text.contains("\"Hello ${title}\""), "{text}");
}

#[test]
fn a_language_nothing_writes_says_what_it_does_write() {
    let error = author::write(&component(), &"react".parse().expect("a language"))
        .expect_err("nothing writes react");
    assert!(error.contains("vue"), "{error}");
}
