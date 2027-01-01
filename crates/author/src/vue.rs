//! Writing a component as a Vue single-file component a person edits.

use emit::Writer;
use ir::{
    Action, Attribute, Component, Element, ElementKind, Expr, Node, TextPart, Type, Value, Width,
};

use crate::expr::{Dialect, quoted, write as expression};

/// What `<script setup>` reads: a property is reached through the object that declared it.
const IN_SCRIPT: Dialect = Dialect::TypeScriptInScript;

const TS: Dialect = Dialect::TypeScript;

/// The whole file: the script block, then the template.
pub fn write(component: &Component) -> String {
    // Two spaces, and nothing indented inside the script block, which is how Vue is written.
    let mut out = Writer::new("  ");
    script(&mut out, component);
    out.blank();
    out.block("<template>", "</template>", |out| {
        node(out, &component.body);
    });
    out.finish()
}

/// `<script setup lang="ts">`: the props, the events, the state and the derived values.
fn script(out: &mut Writer, component: &Component) {
    out.line("<script setup lang=\"ts\">");
    if let Some(doc) = &component.doc {
        out.comment("// ", doc);
    }
    framework_imports(out, component);
    for import in &component.imports {
        out.line(format!(
            "import type {{ {} }} from {}",
            import.name,
            quoted(&import.module, TS)
        ));
    }
    // A component that reads the same at every width says so, because the rule that holds every
    // other component to a layout per width class has to be answerable.
    if component.fixed_layout {
        out.line("defineOptions({ fixedLayout: true })");
    }
    if !component.props.is_empty() {
        let fields: Vec<String> = component
            .props
            .iter()
            .map(|prop| {
                // An optional prop is marked once, by the question mark; adding `| undefined`
                // as well says the same thing twice and reads back as a union of types.
                match &prop.ty {
                    Type::Optional { of } => format!("{}?: {}", prop.name, ts_type(of)),
                    ty if prop.default.is_some() => format!("{}?: {}", prop.name, ts_type(ty)),
                    ty => format!("{}: {}", prop.name, ts_type(ty)),
                }
            })
            .collect();
        // A value a caller may leave out is given beside the props, which is how a template
        // reads one name whether it was passed or not.
        let defaults: Vec<String> = component
            .props
            .iter()
            .filter_map(|prop| {
                let default = prop.default.as_ref()?;
                Some(format!("{}: {}", prop.name, expression(default, TS)))
            })
            .collect();
        if defaults.is_empty() {
            out.line(format!(
                "const props = defineProps<{{ {} }}>()",
                fields.join("; ")
            ));
        } else {
            out.line(format!(
                "const props = withDefaults(defineProps<{{ {} }}>(), {{ {} }})",
                fields.join("; "),
                defaults.join(", ")
            ));
        }
    }
    if !component.events.is_empty() {
        let fields: Vec<String> = component
            .events
            .iter()
            .map(|event| {
                // A payload the author named keeps its name, which TypeScript writes as a named
                // member of the tuple.
                let params: Vec<String> = event
                    .params
                    .iter()
                    .enumerate()
                    .map(|(i, p)| {
                        if p.name == format!("value{i}") {
                            ts_type(&p.ty)
                        } else {
                            format!("{}: {}", p.name, ts_type(&p.ty))
                        }
                    })
                    .collect();
                format!("{}: [{}]", event.name, params.join(", "))
            })
            .collect();
        out.line(format!(
            "const emit = defineEmits<{{ {} }}>()",
            fields.join("; ")
        ));
    }
    for state in &component.state {
        // A value that keeps turning is the loop itself, not a value held in a box.
        if let ir::Expr::Turn { .. } = state.initial {
            out.line(format!(
                "const {} = {}",
                state.name,
                expression(&state.initial, TS)
            ));
            continue;
        }
        // State that starts empty says nothing about what it will hold, so the type is written on
        // the call. State that starts from a value already says it.
        let held = if matches!(state.initial, ir::Expr::Nothing { .. }) {
            format!("<{}>", ts_type(&state.ty))
        } else {
            String::new()
        };
        out.line(format!(
            "const {} = ref{held}({})",
            state.name,
            expression(&state.initial, IN_SCRIPT)
        ));
    }
    derived(out, component);
    out.line("</script>");
}

/// A value worked out from the others, which reads its properties through the object that
/// declared them.
fn derived(out: &mut Writer, component: &Component) {
    for computed in &component.computed {
        out.line(format!(
            "const {} = computed(() => {})",
            computed.name,
            expression(&computed.expr, IN_SCRIPT)
        ));
    }
}

/// What the language itself has to be given: a derived value and a piece of state are a
/// framework's own words, and a file that uses one without saying where it came from is a file an
/// editor marks red from the first line.
fn framework_imports(out: &mut Writer, component: &Component) {
    let mut wanted: Vec<&str> = Vec::new();
    if !component.computed.is_empty() {
        wanted.push("computed");
    }
    if !component.state.is_empty() {
        wanted.push("ref");
    }
    if !wanted.is_empty() {
        out.line(format!("import {{ {} }} from 'vue'", wanted.join(", ")));
    }
}

/// One node of the view tree.
fn node(out: &mut Writer, node: &Node) {
    match node {
        Node::Element { element } => tag(out, element, &[]),
        Node::Text { parts, .. } => out.line(text(parts)),
        Node::Fragment { children, .. } => {
            for child in children {
                self::node(out, child);
            }
        }
        Node::Conditional {
            branches, fallback, ..
        } => {
            for (index, branch) in branches.iter().enumerate() {
                let directive = if index == 0 { "v-if" } else { "v-else-if" };
                let condition = format!("{directive}=\"{}\"", expression(&branch.condition, TS));
                with_directives(out, &branch.body, &[condition]);
            }
            if let Some(fallback) = fallback {
                with_directives(out, fallback, &["v-else".to_owned()]);
            }
        }
        Node::Each {
            item,
            index,
            list,
            key,
            body,
            ..
        } => {
            let binding = match (index, list) {
                // A template counts a number from one and Weft counts positions from nothing, so
                // a counted loop binds the position beside each number and drops the number.
                (Some(index), Expr::Range { .. }) => format!("(_, {index})"),
                (None, Expr::Range { .. }) => format!("(_, {item})"),
                (Some(index), _) => format!("({item}, {index})"),
                (None, _) => item.clone(),
            };
            let directives = vec![
                format!("v-for=\"{binding} in {}\"", expression(list, TS)),
                format!(":key=\"{}\"", expression(key, TS)),
            ];
            with_directives(out, body, &directives);
        }
        Node::Adaptive {
            arms, by_window, ..
        } => {
            let open = if *by_window {
                "<Adaptive by-window>"
            } else {
                "<Adaptive>"
            };
            out.block(open, "</Adaptive>", |out| {
                for (class, arm) in arms.entries() {
                    out.block(
                        format!("<template #{}>", class.as_str()),
                        "</template>",
                        |out| self::node(out, arm),
                    );
                }
            });
        }
    }
}

/// A node that carries directives written by the node around it.
fn with_directives(out: &mut Writer, node: &Node, directives: &[String]) {
    match node {
        Node::Element { element } => tag(out, element, directives),
        // Anything that is not one element is wrapped, because a directive rides on a tag. A
        // `<template>` is Vue's own transparent wrapper: a `VStack` here would have arranged what
        // the component only grouped, so a conditional holding two things came back as a column.
        other => out.block(
            format!("<template {}>", directives.join(" ")),
            "</template>",
            |out| self::node(out, other),
        ),
    }
}

/// One element, with its attributes, its handlers and its children.
fn tag(out: &mut Writer, element: &Element, directives: &[String]) {
    let name = match &element.kind {
        ElementKind::Primitive { primitive } => primitive.name().to_owned(),
        ElementKind::Component { name } | ElementKind::Extern { name } => name.clone(),
    };
    let mut parts: Vec<String> = directives.to_vec();
    for attribute in &element.attributes {
        if let Some(written) = attr(attribute) {
            parts.push(written);
        }
    }
    for (key, value) in a11y(element) {
        parts.push(format!("{key}=\"{value}\""));
    }
    for handler in &element.handlers {
        parts.push(format!(
            "@{}=\"{}\"",
            handler.event,
            action(&handler.action)
        ));
    }
    let open = if parts.is_empty() {
        format!("<{name}>")
    } else {
        format!("<{name} {}>", parts.join(" "))
    };

    // What is drawn over it is an `<Overlay>` among the children rather than a child of its own,
    // which is how this language names a thing that is not part of the flow.
    let covered = element.overlay.as_deref();
    if element.children.is_empty() && covered.is_none() {
        let open = open.trim_end_matches('>').to_owned();
        out.line(format!("{open} />"));
        return;
    }
    // Text sits on the tag's own line, the way a person writes it.
    if let [Node::Text { parts, .. }] = element.children.as_slice()
        && covered.is_none()
    {
        out.line(format!("{open}{}</{name}>", text(parts)));
        return;
    }
    out.block(open, format!("</{name}>"), |out| {
        for child in &element.children {
            node(out, child);
        }
        if let Some(over) = covered {
            let head = over.alignment.as_deref().map_or_else(
                || "<Overlay>".to_owned(),
                |named| format!("<Overlay align=\"{named}\">"),
            );
            out.block(head, "</Overlay>", |out| node(out, &over.body));
        }
    });
}

/// One attribute, bound where it holds an expression and plain where it holds a word.
fn attr(attribute: &Attribute) -> Option<String> {
    // A slot name is written by the `<Adaptive>` arm it belongs to, not as an attribute.
    if attribute.name == "slot" {
        return None;
    }
    if let Some(Value::Width { width }) = attribute.value.base() {
        return Some(format!("{}=\"{}\"", attribute.name, self::width(width)));
    }
    if attribute.value.is_uniform() {
        let value = attribute.value.base()?;
        return Some(match value {
            Value::Keyword { keyword } => format!("{}=\"{keyword}\"", attribute.name),
            other => format!(":{}=\"{}\"", attribute.name, value_text(other)),
        });
    }
    let arms: Vec<String> = attribute
        .value
        .entries()
        .map(|(class, value)| format!("{}: {}", class.as_str(), value_text(value)))
        .collect();
    Some(format!(":{}=\"{{ {} }}\"", attribute.name, arms.join(", ")))
}

/// A value as the expression a bound attribute holds.
fn value_text(value: &Value) -> String {
    match value {
        Value::Token { token } => token.written(),
        Value::Expr { expr } => expression(expr, TS),
        Value::Keyword { keyword } => quoted(keyword, TS),
        Value::Width { width } => quoted(&self::width(width), TS),
    }
}

/// A width in the spelling the reader reads back.
fn width(width: &Width) -> String {
    match width {
        Width::Fit => "fit".to_owned(),
        Width::Fill => "fill".to_owned(),
        Width::FillWhen { when } => format!("fillWhen({})", expression(when, TS)),
        Width::Max { limit } => format!("max({})", emit::number(*limit)),
        Width::GivenMax { value } => format!("givenMax({})", expression(value, TS)),
        Width::Fixed { value } => format!("fixed({})", emit::number(*value)),
        // Worked out as the page draws, which the reader reads back as the value it was given.
        Width::Given { value } => format!("given({})", expression(value, TS)),
    }
}

/// The accessibility attributes, in the order a reader reads them.
fn a11y(element: &Element) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for (name, value) in [
        ("label", &element.a11y.label),
        ("hint", &element.a11y.hint),
        ("value", &element.a11y.value),
    ] {
        let Some(value) = value else { continue };
        // A plain string is written plainly; anything else is bound.
        match value {
            Value::Expr {
                expr: Expr::Text { value, .. },
            } => out.push((format!("a11y-{name}"), value.clone())),
            other => out.push((format!(":a11y-{name}"), value_text(other))),
        }
    }
    if element.a11y.hidden {
        out.push(("a11y-hidden".to_owned(), "true".to_owned()));
    }
    if element.a11y.heading {
        out.push(("a11y-heading".to_owned(), "true".to_owned()));
    }
    if let Some(selected) = &element.a11y.selected {
        out.push((":a11y-selected".to_owned(), value_text(selected)));
    }
    if let Some(order) = &element.a11y.order {
        out.push((":a11y-order".to_owned(), value_text(order)));
    }
    if element.a11y.merge_children {
        out.push(("a11y-merge".to_owned(), "true".to_owned()));
    }
    out
}

/// What a handler does, as the expression a template writes.
fn action(action: &Action) -> String {
    match action {
        Action::Emit { event, args } => {
            let mut written = vec![quoted(event, TS)];
            written.extend(args.iter().map(|arg| expression(arg, TS)));
            format!("emit({})", written.join(", "))
        }
        Action::SetState { name, value } => {
            format!("{name} = {}", expression(value, TS))
        }
        Action::ToggleState { name } => format!("{name} = !{name}"),
    }
}

/// Text with its interpolation in braces.
fn text(parts: &[TextPart]) -> String {
    parts
        .iter()
        .map(|part| match part {
            TextPart::Literal { text } => text.clone(),
            TextPart::Interpolation { expr } => {
                format!("{{{{ {} }}}}", expression(expr, TS))
            }
        })
        .collect()
}

/// A Weft type as the `TypeScript` a person writes.
fn ts_type(ty: &Type) -> String {
    match ty {
        Type::Text => "string".to_owned(),
        // A count is written `Whole` in a template, which the generated file declares as a
        // `number`: TypeScript has one number and the natives have two.
        Type::Int => "Whole".to_owned(),
        Type::Number => "number".to_owned(),
        Type::Bool => "boolean".to_owned(),
        Type::Enum { cases } => cases
            .iter()
            .map(|case| format!("'{case}'"))
            .collect::<Vec<_>>()
            .join(" | "),
        Type::Model { name, .. } => name.clone(),
        // A design token has a type of its own on every platform and none in TypeScript, where a
        // colour and a word are both a string. Each kind is named, so a component transferred to
        // Vue and back keeps the colour its prop takes rather than reading back as a word.
        Type::Token { kind } => kind.written().to_owned(),
        Type::List { of } => format!("{}[]", ts_type(of)),
        // Absent has two words on the web: a prop left off, and an api saying a thing is not
        // there. A component takes both, which is what an optional means.
        Type::Optional { of } => format!("{} | null | undefined", ts_type(of)),
        Type::Callback { params } => {
            let parameters: Vec<String> = params
                .iter()
                .enumerate()
                .map(|(i, param)| format!("value{i}: {}", ts_type(param)))
                .collect();
            format!("({}) => void", parameters.join(", "))
        }
    }
}
