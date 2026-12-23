//! Writing a component as the `SwiftUI` a person edits.

use emit::Writer;
use ir::{Action, Component, Element, ElementKind, Node, TextPart, Type, Value, Width};

use crate::expr::{Dialect, quoted, write as expression};

const SWIFT: Dialect = Dialect::Swift;

/// The whole file: the import, the struct, its members and its body.
pub fn write(component: &Component) -> String {
    let mut out = Writer::new("  ");
    out.line("import SwiftUI");
    for import in &component.imports {
        out.line(format!("import {}", import.module));
    }
    out.blank();
    out.block(
        format!("struct {}: WeftComponent {{", component.name),
        "}",
        |out| {
            members(out, component);
            out.blank();
            out.block("var body: some View {", "}", |out| {
                node(out, &component.body);
            });
        },
    );
    out.finish()
}

/// The props, the events and the state, in the order a reader reads them.
fn members(out: &mut Writer, component: &Component) {
    for prop in &component.props {
        out.line(format!("let {}: {}", prop.name, swift_type(&prop.ty)));
    }
    for event in &component.events {
        let params: Vec<String> = event.params.iter().map(|p| swift_type(&p.ty)).collect();
        let ignored: Vec<&str> = event.params.iter().map(|_| "_").collect();
        let empty = if params.is_empty() {
            "{}".to_owned()
        } else {
            format!("{{ {} in }}", ignored.join(", "))
        };
        out.line(format!(
            "var on{}: ({}) -> Void = {empty}",
            emit::upper_camel(&event.name),
            params.join(", ")
        ));
    }
    for state in &component.state {
        out.line(format!(
            "@State private var {} = {}",
            state.name,
            expression(&state.initial, SWIFT)
        ));
    }
    for computed in &component.computed {
        out.block(
            format!("var {}: some Equatable {{", computed.name),
            "}",
            |out| out.line(expression(&computed.expr, SWIFT)),
        );
    }
}

/// One node of the view tree.
fn node(out: &mut Writer, node: &Node) {
    match node {
        Node::Element { element } => view(out, element),
        Node::Text { parts, .. } => out.line(format!("Text({})", text(parts))),
        Node::Fragment { children, .. } => {
            for child in children {
                self::node(out, child);
            }
        }
        Node::Conditional {
            branches, fallback, ..
        } => {
            for (index, branch) in branches.iter().enumerate() {
                let word = if index == 0 { "if" } else { "} else if" };
                out.line(format!(
                    "{word} {} {{",
                    expression(&branch.condition, SWIFT)
                ));
                out.indented(|out| self::node(out, &branch.body));
            }
            if let Some(fallback) = fallback {
                out.line("} else {");
                out.indented(|out| self::node(out, fallback));
            }
            out.line("}");
        }
        Node::Each {
            item, list, body, ..
        } => {
            out.block(
                format!("for {item} in {} {{", expression(list, SWIFT)),
                "}",
                |out| self::node(out, body),
            );
        }
        // A width switch is the one thing SwiftUI reads from the environment, so it is a group
        // with the compact arm in it; the reader puts no arms in the IR from Swift.
        Node::Adaptive { arms, .. } => {
            if let Some(arm) = arms.base() {
                self::node(out, arm);
            }
        }
    }
}

/// One element: its call, its block, and the modifier chain under it.
fn view(out: &mut Writer, element: &Element) {
    let name = match &element.kind {
        ElementKind::Primitive { primitive } => match primitive {
            ir::Primitive::Scroll => "ScrollView".to_owned(),
            other => other.name().to_owned(),
        },
        ElementKind::Component { name } | ElementKind::Extern { name } => name.clone(),
    };

    let mut arguments: Vec<String> = Vec::new();
    if let Some(parts) = inline_text(element) {
        arguments.push(text(parts));
    }
    for attribute in &element.attributes {
        if let Some(label) = argument_label(&attribute.name)
            && let Some(value) = attribute.value.base()
        {
            arguments.push(format!("{label}: {}", value_text(value)));
        }
    }
    if let Some(handler) = element.handlers.first() {
        arguments.push(format!("action: {}", action(&handler.action)));
    }

    let children: Vec<&Node> = element
        .children
        .iter()
        .filter(|child| !matches!(child, Node::Text { .. }) || inline_text(element).is_none())
        .collect();

    let modifiers = self::modifiers(element);
    let call = if arguments.is_empty() {
        name.clone()
    } else {
        format!("{name}({})", arguments.join(", "))
    };

    if children.is_empty() {
        let line = if arguments.is_empty() {
            format!("{call}()")
        } else {
            call
        };
        out.line(line);
    } else if element.handlers.is_empty() {
        out.block(format!("{call} {{"), "}", |out| {
            for child in children {
                node(out, child);
            }
        });
    } else {
        // A control's children ride in its `label:` argument, which is where the reader looks.
        let open = call.trim_end_matches(')').to_owned();
        out.block(format!("{open}, label: {{"), "})", |out| {
            for child in children {
                node(out, child);
            }
        });
    }

    out.indented(|out| {
        for modifier in modifiers {
            out.line(modifier);
        }
    });
}

/// The text an element writes as its first argument rather than as a child.
fn inline_text(element: &Element) -> Option<&[TextPart]> {
    if element.kind.primitive() != Some(ir::Primitive::Text) {
        return None;
    }
    match element.children.first() {
        Some(Node::Text { parts, .. }) => Some(parts),
        _ => None,
    }
}

/// The label an attribute is written with when it rides in the call rather than as a modifier.
fn argument_label(name: &str) -> Option<&'static str> {
    match name {
        "spacing" => Some("spacing"),
        "align" => Some("alignment"),
        "url" => Some("url"),
        "name" => Some("name"),
        "fit" => Some("fit"),
        _ => None,
    }
}

/// Every modifier the element carries, in the order a reader reads them back.
fn modifiers(element: &Element) -> Vec<String> {
    let mut out = Vec::new();
    for attribute in &element.attributes {
        if argument_label(&attribute.name).is_some() || attribute.name == "slot" {
            continue;
        }
        let Some(value) = attribute.value.base() else {
            continue;
        };
        if let Value::Width { width } = value {
            out.push(frame(width));
            continue;
        }
        let written = value_text(value);
        out.push(match attribute.name.as_str() {
            "padding" => format!(".padding({written})"),
            "background" => format!(".background({written})"),
            "foreground" => format!(".foregroundStyle({written})"),
            "type" => format!(".weftType({written})"),
            "line-limit" => format!(".lineLimit({written})"),
            "opacity" => format!(".opacity({written})"),
            "radius" => format!(".clipShape(.rect(cornerRadius: {written}))"),
            other => format!(".{}({written})", emit::lower_camel(other)),
        });
    }
    if let Some(label) = &element.a11y.label {
        out.push(format!(".accessibilityLabel({})", value_text(label)));
    }
    if let Some(hint) = &element.a11y.hint {
        out.push(format!(".accessibilityHint({})", value_text(hint)));
    }
    if element.a11y.hidden {
        out.push(".accessibilityHidden(true)".to_owned());
    }
    if element.a11y.merge_children {
        out.push(".accessibilityElement(children: .combine)".to_owned());
    }
    out
}

/// A width as the frame that carries it.
fn frame(width: &Width) -> String {
    match width {
        Width::Fit => ".frame(maxWidth: nil)".to_owned(),
        Width::Fill => ".frame(maxWidth: .infinity)".to_owned(),
        Width::Max { limit } => format!(".frame(maxWidth: {})", emit::number(*limit)),
        Width::Fixed { value } => format!(".frame(width: {})", emit::number(*value)),
    }
}

/// A value as the Swift expression that reads back as it.
fn value_text(value: &Value) -> String {
    match value {
        Value::Token { token } => Dialect::Swift.token_name(&token.written()),
        Value::Expr { expr } => expression(expr, SWIFT),
        Value::Keyword { keyword } => format!(".{keyword}"),
        Value::Width { width } => frame(width),
    }
}

/// What a handler does, as the closure a control takes.
fn action(action: &Action) -> String {
    match action {
        Action::Emit { event, args } => {
            let written: Vec<String> = args.iter().map(|arg| expression(arg, SWIFT)).collect();
            let call = format!("on{}({})", emit::upper_camel(event), written.join(", "));
            if args.is_empty() {
                format!("on{}", emit::upper_camel(event))
            } else {
                format!("{{ {call} }}")
            }
        }
        Action::SetState { name, value } => {
            format!("{{ {name} = {} }}", expression(value, SWIFT))
        }
        Action::ToggleState { name } => format!("{{ {name}.toggle() }}"),
    }
}

/// Text as the literal or the interpolation a reader reads back.
fn text(parts: &[TextPart]) -> String {
    match parts {
        [TextPart::Literal { text }] => quoted(text, SWIFT),
        [TextPart::Interpolation { expr }] => expression(expr, SWIFT),
        many => {
            let inner: String = many
                .iter()
                .map(|part| match part {
                    TextPart::Literal { text } => text.clone(),
                    TextPart::Interpolation { expr } => {
                        format!("\\({})", expression(expr, SWIFT))
                    }
                })
                .collect();
            format!("\"{inner}\"")
        }
    }
}

/// A Weft type as the Swift a person writes.
fn swift_type(ty: &Type) -> String {
    match ty {
        // An enum crosses the boundary as the text of its case, which is what the reader reads.
        Type::Text | Type::Enum { .. } => "String".to_owned(),
        Type::Int => "Int".to_owned(),
        Type::Number => "Double".to_owned(),
        Type::Bool => "Bool".to_owned(),
        Type::Model { name, .. } => name.clone(),
        Type::Token { kind } => match kind {
            ir::TokenKind::Number => "Double".to_owned(),
            _ => "String".to_owned(),
        },
        Type::List { of } => format!("[{}]", swift_type(of)),
        Type::Optional { of } => format!("{}?", swift_type(of)),
        Type::Callback { params } => {
            let parameters: Vec<String> = params.iter().map(swift_type).collect();
            format!("({}) -> Void", parameters.join(", "))
        }
    }
}
