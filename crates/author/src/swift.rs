//! Writing a component as the `SwiftUI` a person edits.

use emit::Writer;
use ir::{Action, Component, Element, ElementKind, Node, Responsive, TextPart, Type, Value, Width};

use crate::expr::{Dialect, quoted, write as expression};

const SWIFT: Dialect = Dialect::Swift;

/// The whole file: the import, the struct, its members and its body.
pub fn write(component: &Component) -> String {
    let mut out = Writer::new("  ");
    out.line("import SwiftUI");
    for import in &component.imports {
        // The model is named, not just the module it comes from: `import Core` alone said where
        // to look and the type came back unknown to the other two targets.
        out.line(format!("import {}.{}", import.module, import.name));
    }
    out.blank();
    if let Some(doc) = &component.doc {
        out.comment("/// ", doc);
    }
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
    // A prop of a fixed set of names is an enum, declared where the reader looks for it.
    for (name, cases) in enums(component) {
        out.block(format!("enum {name}: String {{"), "}", |out| {
            for case in cases {
                out.line(format!("case {case}"));
            }
        });
        out.blank();
    }
    for prop in &component.props {
        let ty = match innermost(&prop.ty) {
            Type::Enum { .. } => named_type(&prop.ty, &emit::upper_camel(&prop.name)),
            _ => swift_type(&prop.ty),
        };
        match &prop.default {
            // A prop a caller may leave out is a `var` with the value it is left out for.
            Some(default) => out.line(format!(
                "var {}: {ty} = {}",
                prop.name,
                expression(default, SWIFT)
            )),
            None => out.line(format!("let {}: {ty}", prop.name)),
        }
    }
    for event in &component.events {
        // A payload the author named keeps its name, written the way Swift names a closure's
        // argument. One Weft never named is left as a bare type.
        let params: Vec<String> = event
            .params
            .iter()
            .enumerate()
            .map(|(i, p)| {
                if p.name == format!("value{i}") {
                    swift_type(&p.ty)
                } else {
                    format!("_ {}: {}", p.name, swift_type(&p.ty))
                }
            })
            .collect();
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
        // A value that keeps turning is the loop itself, which says its own type.
        if let ir::Expr::Turn { .. } = state.initial {
            out.line(format!(
                "@State private var {} = {}",
                state.name,
                expression(&state.initial, SWIFT)
            ));
            continue;
        }
        // State that starts empty says nothing about what it will hold, so the type is written
        // beside it. State that starts from a value already says it.
        let held = if matches!(state.initial, ir::Expr::Nothing { .. }) {
            format!(": {}", swift_type(&state.ty))
        } else {
            String::new()
        };
        out.line(format!(
            "@State private var {}{held} = {}",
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
    // A component that reads the same at every width says so, because the rule that holds every
    // other component to a layout per width class has to be answerable.
    if component.fixed_layout {
        out.blank();
        out.line("static let weftFixedLayout = true");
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
            item,
            list,
            key,
            body,
            ..
        } => {
            // What the item is drawn under is said on the element the loop draws, as `.id(…)`,
            // which is where the reader looks for it. Left off, every list came back keyed on
            // the whole item and a row kept its neighbour's state when the list changed.
            let mut drawn = (**body).clone();
            if let Node::Element { element } = &mut drawn
                && *key != ir::Expr::bound(item.clone(), ir::Binding::LoopItem, key.span())
            {
                element.attributes.push(ir::Attribute::uniform(
                    "key",
                    Value::Expr { expr: key.clone() },
                    key.span(),
                ));
            }
            out.block(
                format!("for {item} in {} {{", expression(list, SWIFT)),
                "}",
                |out| self::node(out, &drawn),
            );
        }
        Node::Adaptive {
            arms, by_window, ..
        } => {
            let subject = if *by_window {
                "weftWindowWidth"
            } else {
                "weftWidth"
            };
            out.block(format!("switch {subject} {{"), "}", |out| {
                for (class, arm) in arms.entries() {
                    out.line(format!("case .{}:", class.as_str()));
                    out.indented(|out| self::node(out, arm));
                }
                // The classes inherit upward, so anything above the largest written arm draws it.
                let largest = arms.classes().last().and_then(|class| arms.at(class));
                if arms.classes().count() < ir::WidthClass::ALL.len()
                    && let Some(largest) = largest
                {
                    out.line("default:");
                    out.indented(|out| self::node(out, largest));
                }
            });
        }
    }
}

/// One element: its call, its block, and the modifier chain under it.
fn view(out: &mut Writer, element: &Element) {
    let name = match &element.kind {
        ElementKind::Primitive { primitive } => match primitive {
            ir::Primitive::Scroll => "ScrollView".to_owned(),
            ir::Primitive::Grid => "LazyVGrid".to_owned(),
            ir::Primitive::Progress => "ProgressView".to_owned(),
            ir::Primitive::Flow => "WeftFlow".to_owned(),
            other => other.name().to_owned(),
        },
        ElementKind::Component { name } | ElementKind::Extern { name } => name.clone(),
    };

    let component = element.kind.primitive().is_none();
    let mut arguments: Vec<String> = Vec::new();
    if let Some(parts) = inline_text(element) {
        arguments.push(text(parts));
    }
    for attribute in &element.attributes {
        // Which way a scroll goes rides in its call without a label, the way SwiftUI writes it,
        // and so does the name of a slot: `Slot("mark")` is what a person writes.
        // Which slot is which rides in the call without a label: `Slot("mark")` names one and
        // `Slot(0)` numbers one, which is what a person writes and what the reader reads.
        if (attribute.name == "axis" && element.kind.primitive() == Some(ir::Primitive::Scroll))
            || (matches!(attribute.name.as_str(), "name" | "index")
                && element.kind.primitive() == Some(ir::Primitive::Slot))
        {
            arguments.push(written(&attribute.value));
        } else if attribute.name == "columns" {
            // A grid takes its columns as the platform's own list of items, whose count is the
            // one number that matters. A bare count named a type `SwiftUI` does not accept.
            let spacing = element
                .attribute("spacing")
                .map_or_else(|| "0".to_owned(), |found| written(&found.value));
            arguments.push(format!(
                "columns: Array(repeating: GridItem(.flexible(), spacing: {spacing}), \
                 count: {})",
                written(&attribute.value)
            ));
        } else if let Some(label) = argument_label(&attribute.name) {
            arguments.push(format!("{label}: {}", written(&attribute.value)));
        } else if component && !ir::placement(&attribute.name) {
            // A component takes what it declares as an argument of its own. Written as a modifier
            // instead, an adapter's tint was a modifier `SwiftUI` has never had.
            arguments.push(format!(
                "{}: {}",
                emit::lower_camel(&attribute.name),
                written(&attribute.value)
            ));
        }
    }
    // A control takes one action, the tap; a second tap rides as a modifier below. A component
    // takes a callback per event it declares.
    if element.kind.primitive().is_some() {
        if let Some(handler) = element.handler("tap") {
            arguments.push(format!("action: {}", action(&handler.action)));
        }
    } else {
        for handler in &element.handlers {
            arguments.push(format!(
                "on{}: {}",
                emit::upper_camel(&handler.event),
                action(&handler.action)
            ));
        }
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
    } else if element.handlers.is_empty() || component {
        out.block(format!("{call} {{"), "}", |out| {
            for child in children {
                node(out, child);
            }
        });
    } else {
        // A control's children ride in its `label:` argument, which is where the reader looks.
        // A component's ride in a trailing closure: `label:` named an argument it never had.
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
    overlay(out, element);
}

/// What is drawn over an element, written the way this language says it.
fn overlay(out: &mut Writer, element: &Element) {
    let Some(over) = &element.overlay else {
        return;
    };
    let head = over.alignment.as_deref().map_or_else(
        || ".overlay {".to_owned(),
        |named| format!(".overlay(alignment: .{named}) {{"),
    );
    out.indented(|out| {
        out.block(head, "}", |out| node(out, &over.body));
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
        "columns" => Some("columns"),
        "align" => Some("alignment"),
        "url" => Some("url"),
        "name" => Some("name"),
        "fit" => Some("fit"),
        _ => None,
    }
}

/// Every modifier the element carries, in the order a reader reads them back.
/// Rounded at one end only, which is the shape of anything rising from an edge: the corners it
/// meets the screen at stay square.
fn one_end(said: &str, written: &str) -> String {
    let (one, other) = if said == "radius-top" {
        ("topLeadingRadius", "topTrailingRadius")
    } else {
        ("bottomLeadingRadius", "bottomTrailingRadius")
    };
    format!(".clipShape(.rect({one}: {written}, {other}: {written}))")
}

/// What assistive technology is told about an element, which is said after everything that draws it.
fn told(element: &Element) -> Vec<String> {
    let mut out = Vec::new();
    if let Some(label) = &element.a11y.label {
        out.push(format!(".accessibilityLabel({})", value_text(label)));
    }
    if let Some(value) = &element.a11y.value {
        out.push(format!(".accessibilityValue({})", value_text(value)));
    }
    if let Some(hint) = &element.a11y.hint {
        out.push(format!(".accessibilityHint({})", value_text(hint)));
    }
    if element.a11y.hidden {
        out.push(".accessibilityHidden(true)".to_owned());
    }
    out
}

/// A share of the parent along an axis, as `SwiftUI` spells it. A share worked out from more than
/// one word is bracketed, so the length multiplies the whole of it and not its first word.
fn share_modifier(attribute: &ir::Attribute) -> Option<String> {
    let axis = match attribute.name.as_str() {
        "width-share" => "horizontal",
        "height-share" => "vertical",
        _ => return None,
    };
    let share = written(&attribute.value);
    let share = if share
        .chars()
        .all(|c| c.is_alphanumeric() || c == '.' || c == '_')
    {
        share
    } else {
        format!("({share})")
    };
    Some(format!(
        ".containerRelativeFrame(.{axis}) {{ length, _ in length * {share} }}"
    ))
}

fn modifiers(element: &Element) -> Vec<String> {
    let mut out = double_tap(element);
    let component = element.kind.primitive().is_none();
    for attribute in &element.attributes {
        if argument_label(&attribute.name).is_some()
            || attribute.name == "slot"
            || attribute.name == "axis"
            || attribute.name == "columns"
            || (attribute.name == "index" && element.kind.primitive() == Some(ir::Primitive::Slot))
            || (component && !ir::placement(&attribute.name))
        {
            continue;
        }
        // `SwiftUI` has no fraction of its own, so a share of the container reads the length from
        // the container it is in. Written under its Weft name it was not Swift at all.
        if let Some(shared) = share_modifier(attribute) {
            out.push(shared);
            continue;
        }
        // Where a scroll opens is a modifier of its own, named as `SwiftUI` names it.
        if attribute.name == "anchor" {
            out.push(format!(
                ".defaultScrollAnchor({})",
                written(&attribute.value)
            ));
            continue;
        }
        if let Some(Value::Width { width }) = attribute.value.base() {
            out.push(if attribute.name == "height" {
                frame_height(width)
            } else {
                frame(width)
            });
            continue;
        }
        if attribute.value.is_empty() {
            continue;
        }
        let written = self::written(&attribute.value);
        out.push(match attribute.name.as_str() {
            "padding" => format!(".padding({written})"),
            // Swift names the side inside the call: `.padding(.top, 8)`.
            "padding-top" | "padding-bottom" | "padding-leading" | "padding-trailing"
            | "padding-x" | "padding-y" => {
                format!(".padding(.{}, {written})", swift_edge(&attribute.name))
            }
            // What the item is drawn under, which belongs to the loop around it.
            "key" => format!(".id({written})"),
            "background" => format!(".background({written})"),
            "foreground" => format!(".foregroundStyle({written})"),
            "type" => format!(".weftType({written})"),
            // What moves when something changes, the value whose change starts it and the curve
            // it follows are one modifier: both ride with it.
            "motion" => format!(
                ".weftMotion({written}, value: {}{})",
                element
                    .attribute("motion-value")
                    .map_or_else(String::new, |value| self::written(&value.value)),
                element
                    .attribute("curve")
                    .map_or_else(String::new, |curve| {
                        format!(", curve: {}", self::written(&curve.value))
                    })
            ),
            "weight" => format!(".fontWeight({written})"),
            // Digits held to one width, which this language says with nothing in the brackets.
            "digits" => ".monospacedDigit()".to_owned(),
            "line-limit" => format!(".lineLimit({written})"),
            "line-spacing" => format!(".lineSpacing({written})"),
            "tracking" => format!(".tracking({written})"),
            "opacity" => format!(".opacity({written})"),
            "rotation" => format!(".weftTurn({written})"),
            "scale" => format!(".scaleEffect({written})"),
            // Both axes ride one modifier, so whichever comes first writes the whole of it.
            "nudge-x" => nudged(element),
            "nudge-y" if element.attribute("nudge-x").is_none() => nudged(element),

            "shadow" => shadowed(element),
            "aspect" => format!(".aspectRatio({written}, contentMode: .fill)"),
            "radius" => format!(".clipShape(.rect(cornerRadius: {written}))"),
            said @ ("radius-top" | "radius-bottom") => one_end(said, &written),
            "border" => format!(
                ".weftBorder({written}, {}{})",
                border_width(element),
                // How long each dash is rides the edge, after its width.
                element
                    .attribute("border-dash")
                    .map_or_else(String::new, |dash| format!(
                        ", {}",
                        self::written(&dash.value)
                    ))
            ),
            // The width rides with the colour it draws, and the value a motion follows rides
            // with the motion itself.
            // Each of these rides with the attribute it belongs to, so none is written twice.
            "border-width" | "border-dash" | "motion-value" | "curve" | "shadow-radius"
            | "nudge-y" => String::new(),
            other => format!(".{}({written})", emit::lower_camel(other)),
        });
    }
    out.retain(|modifier| !modifier.is_empty());
    out.extend(told(element));
    out.extend(announced(element));
    out
}

/// What the element tells assistive technology beyond the words it is given: whether it is read
/// as one thing, whether it is a heading, whether it is the chosen one, and where in the order a
/// reader meets it.
fn announced(element: &Element) -> Vec<String> {
    let mut out = Vec::new();
    if element.a11y.merge_children {
        out.push(".accessibilityElement(children: .combine)".to_owned());
    }
    if element.a11y.heading {
        out.push(".accessibilityAddTraits(.isHeader)".to_owned());
    }
    if let Some(selected) = &element.a11y.selected {
        out.push(format!(
            ".accessibilityAddTraits({} ? .isSelected : [])",
            value_text(selected)
        ));
    }
    if let Some(order) = &element.a11y.order {
        out.push(format!(".accessibilitySortPriority({})", value_text(order)));
    }
    out
}

/// The hairline's width, which rides with the colour rather than standing on its own.
fn border_width(element: &Element) -> String {
    element
        .attribute("border-width")
        .map_or_else(|| "1".to_owned(), |found| written(&found.value))
}

/// A width as the frame that carries it.
fn frame(width: &Width) -> String {
    match width {
        Width::Fit => ".frame(maxWidth: nil)".to_owned(),
        Width::Fill => ".frame(maxWidth: .infinity)".to_owned(),
        Width::FillWhen { when } => format!(
            ".frame(maxWidth: {} ? .infinity : nil)",
            expression(when, SWIFT)
        ),
        Width::Max { limit } => format!(".frame(maxWidth: {})", emit::number(*limit)),
        Width::GivenMax { value } => format!(".frame(maxWidth: {})", expression(value, SWIFT)),
        Width::Fixed { value } => format!(".frame(width: {})", emit::number(*value)),
        // Worked out as it draws, so what is written is the value rather than a number.
        Width::Given { value } => format!(".frame(width: {})", expression(value, SWIFT)),
    }
}

/// A height as the frame that carries it.
fn frame_height(width: &Width) -> String {
    match width {
        Width::Fit => ".frame(maxHeight: nil)".to_owned(),
        Width::Fill => ".frame(maxHeight: .infinity)".to_owned(),
        Width::FillWhen { when } => format!(
            ".frame(maxHeight: {} ? .infinity : nil)",
            expression(when, SWIFT)
        ),
        Width::Max { limit } => format!(".frame(maxHeight: {})", emit::number(*limit)),
        Width::GivenMax { value } => format!(".frame(maxHeight: {})", expression(value, SWIFT)),
        Width::Fixed { value } => format!(".frame(height: {})", emit::number(*value)),
        Width::Given { value } => format!(".frame(height: {})", expression(value, SWIFT)),
    }
}

/// An attribute's value, as one expression even when it differs by width class.
fn written(value: &Responsive<Value>) -> String {
    if value.is_uniform() {
        return value.base().map_or_else(|| "nil".to_owned(), value_text);
    }
    let arms: Vec<String> = value
        .entries()
        .map(|(class, value)| format!("{}: {}", class.as_str(), value_text(value)))
        .collect();
    format!("weftWidth.pick({})", arms.join(", "))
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

/// A type whose innermost part is the named enum, keeping any list or optional around it.
fn named_type(ty: &Type, name: &str) -> String {
    match ty {
        Type::List { of } => format!("[{}]", named_type(of, name)),
        Type::Optional { of } => format!("{}?", named_type(of, name)),
        _ => name.to_owned(),
    }
}

/// The enums a component's props name, each with its cases.
fn enums(component: &Component) -> Vec<(String, Vec<String>)> {
    let mut found: Vec<(String, Vec<String>)> = Vec::new();
    for prop in &component.props {
        let Type::Enum { cases } = innermost(&prop.ty) else {
            continue;
        };
        let name = emit::upper_camel(&prop.name);
        if !found.iter().any(|(known, _)| *known == name) {
            found.push((name, cases.clone()));
        }
    }
    found
}

/// The type inside a list or an optional, which is where an enum hides.
fn innermost(ty: &Type) -> &Type {
    match ty {
        Type::List { of } | Type::Optional { of } => innermost(of),
        other => other,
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
        Type::Token { kind } => kind.in_swift().to_owned(),
        Type::List { of } => format!("[{}]", swift_type(of)),
        Type::Optional { of } => format!("{}?", swift_type(of)),
        Type::Callback { params } => {
            let parameters: Vec<String> = params.iter().map(swift_type).collect();
            format!("({}) -> Void", parameters.join(", "))
        }
    }
}

/// The `SwiftUI` edge a Weft padding attribute names.
fn swift_edge(name: &str) -> &'static str {
    match name {
        "padding-top" => "top",
        "padding-bottom" => "bottom",
        "padding-leading" => "leading",
        "padding-trailing" => "trailing",
        "padding-y" => "vertical",
        _ => "horizontal",
    }
}

/// How far something sits from where the layout put it, written once for both axes.
fn nudged(element: &Element) -> String {
    let at = |name: &str| {
        element
            .attribute(name)
            .map_or_else(|| "0".to_owned(), |found| written(&found.value))
    };
    format!(".weftNudge(x: {}, y: {})", at("nudge-x"), at("nudge-y"))
}

/// The depth under something, written as the one modifier that carries all of it.
fn shadowed(element: &Element) -> String {
    let at = |name: &str, fallback: &str| {
        element
            .attribute(name)
            .map_or_else(|| fallback.to_owned(), |found| written(&found.value))
    };
    format!(
        ".weftShadow(color: {}, radius: {})",
        at("shadow", "WeftColor.ink"),
        at("shadow-radius", "0")
    )
}

/// A second tap on a control, written as the gesture `SwiftUI` spells it.
fn double_tap(element: &Element) -> Vec<String> {
    element
        .handler("double-tap")
        .filter(|_| element.kind.primitive().is_some())
        .map(|handler| {
            vec![format!(
                ".onTapGesture(count: 2, perform: {})",
                action(&handler.action)
            )]
        })
        .unwrap_or_default()
}
