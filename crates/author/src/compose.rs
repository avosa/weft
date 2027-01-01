//! Writing a component as the Jetpack Compose a person edits.

use emit::Writer;
use ir::{
    Action, Component, Element, ElementKind, Expr, Node, Primitive, Responsive, TextPart, Type,
    Value, Width,
};

use crate::expr::{Dialect, quoted, write as expression};

const KOTLIN: Dialect = Dialect::Kotlin;

/// The whole file: the composable, its parameters, its state and its body.
pub fn write(component: &Component) -> String {
    let mut out = Writer::spaces();
    for import in &component.imports {
        out.line(format!("import {}.{}", import.module, import.name));
    }
    if !component.imports.is_empty() {
        out.blank();
    }
    // A prop of a fixed set of names is an enum class, declared where the reader looks for it.
    // It comes before the documentation, which belongs to the component: a doc above the enum
    // instead described the set of names, and the component came back with no doc at all.
    for (name, cases) in enums(component) {
        let written: Vec<String> = cases.iter().map(|case| emit::upper_camel(case)).collect();
        out.line(format!("enum class {name} {{ {} }}", written.join(", ")));
        out.blank();
    }
    if let Some(doc) = &component.doc {
        out.block_comment("/**", " * ", " */", doc);
    }
    out.line("@Composable");
    let parameters = self::parameters(component);
    if parameters.is_empty() {
        out.line(format!("fun {}() {{", component.name));
    } else {
        out.line(format!("fun {}(", component.name));
        out.indented(|out| {
            for parameter in &parameters {
                out.line(format!("{parameter},"));
            }
        });
        out.line(") {");
    }
    out.indented(|out| {
        // A component that reads the same at every width says so, because the rule that holds
        // every other component to a layout per width class has to be answerable. Kotlin has no
        // place for a property on a function, so it is the body's first line.
        if component.fixed_layout {
            out.line("val weftFixedLayout = true");
        }
        for state in &component.state {
            // A value that keeps turning is the loop itself, not a value held in a box.
            if let ir::Expr::Turn { .. } = state.initial {
                out.line(format!(
                    "val {} = {}",
                    state.name,
                    expression(&state.initial, KOTLIN)
                ));
                continue;
            }
            // State that starts empty says nothing about what it will hold, so the type is
            // written on the call. State that starts from a value already says it.
            let held = if matches!(state.initial, ir::Expr::Nothing { .. }) {
                format!("<{}>", kotlin_type(&state.ty))
            } else {
                String::new()
            };
            out.line(format!(
                "var {} by remember {{ mutableStateOf{held}({}) }}",
                state.name,
                expression(&state.initial, KOTLIN)
            ));
        }
        for computed in &component.computed {
            out.line(format!(
                "val {} = remember {{ {} }}",
                computed.name,
                expression(&computed.expr, KOTLIN)
            ));
        }
        node(out, &component.body);
    });
    out.line("}");
    out.finish()
}

/// The props and the events, as the parameters a composable takes.
fn parameters(component: &Component) -> Vec<String> {
    let mut out = Vec::new();
    for prop in &component.props {
        let ty = match innermost(&prop.ty) {
            Type::Enum { .. } => named_type(&prop.ty, &emit::upper_camel(&prop.name)),
            _ => kotlin_type(&prop.ty),
        };
        match &prop.default {
            Some(default) => out.push(format!(
                "{}: {ty} = {}",
                emit::kotlin_safe(&prop.name),
                expression(default, KOTLIN)
            )),
            None => out.push(format!("{}: {ty}", emit::kotlin_safe(&prop.name))),
        }
    }
    for event in &component.events {
        // A payload the author named keeps its name, which Kotlin writes in the lambda type.
        let params: Vec<String> = event
            .params
            .iter()
            .enumerate()
            .map(|(i, p)| {
                if p.name == format!("value{i}") {
                    kotlin_type(&p.ty)
                } else {
                    format!("{}: {}", p.name, kotlin_type(&p.ty))
                }
            })
            .collect();
        out.push(format!(
            "on{}: ({}) -> Unit = {{}}",
            emit::upper_camel(&event.name),
            params.join(", ")
        ));
    }
    out
}

/// A grid's children as cells: a loop is `items`, a choice keeps its arms' cells, a fragment
/// its children's, and any view takes an `item` of its own.
fn cells(out: &mut Writer, node: &Node) {
    match node {
        Node::Each { .. } => self::node(out, node),
        Node::Fragment { children, .. } => {
            for child in children {
                cells(out, child);
            }
        }
        Node::Conditional {
            branches, fallback, ..
        } => {
            for (index, branch) in branches.iter().enumerate() {
                let word = if index == 0 { "if" } else { "} else if" };
                out.line(format!(
                    "{word} ({}) {{",
                    expression(&branch.condition, KOTLIN)
                ));
                out.indented(|out| cells(out, &branch.body));
            }
            if let Some(fallback) = fallback {
                out.line("} else {");
                out.indented(|out| cells(out, fallback));
            }
            out.line("}");
        }
        _ => out.block("item {", "}", |out| self::node(out, node)),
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
                    "{word} ({}) {{",
                    expression(&branch.condition, KOTLIN)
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
            out.block(
                format!(
                    "items({}, key = {{ {} }}) {{ {item} ->",
                    expression(list, KOTLIN),
                    key_of(key, item)
                ),
                "}",
                |out| self::node(out, body),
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
            out.block(format!("when ({subject}) {{"), "}", |out| {
                for (class, arm) in arms.entries() {
                    out.block(
                        format!("WeftWidthClass.{} -> {{", emit::upper_camel(class.as_str())),
                        "}",
                        |out| self::node(out, arm),
                    );
                }
                // The classes inherit upward, so anything above the largest written arm draws it.
                let largest = arms.classes().last().and_then(|class| arms.at(class));
                if arms.classes().count() < ir::WidthClass::ALL.len()
                    && let Some(largest) = largest
                {
                    out.block("else -> {", "}", |out| self::node(out, largest));
                }
            });
        }
    }
}

/// A loop's key, which is `it` when it is the item itself.
fn key_of(key: &ir::Expr, item: &str) -> String {
    // The lambda binds the item as `it`, not under the name the loop gave it: `{ gift.id }`
    // named something nothing in that lambda declares.
    let written = expression(key, KOTLIN);
    match written.strip_prefix(item) {
        Some("") => "it".to_owned(),
        Some(rest) if rest.starts_with('.') => format!("it{rest}"),
        _ => written,
    }
}

/// One element: its call, its arguments and its block.
/// What is drawn over an element, which this language says as a box holding the thing and then
/// the layer: the thing decides the size, and the layer is placed inside it.
fn covered(out: &mut Writer, element: &Element) -> bool {
    let Some(over) = &element.overlay else {
        return false;
    };
    let where_in = over
        .alignment
        .as_deref()
        .map(|named| format!("contentAlignment = Alignment.{}", held_as(named)))
        .unwrap_or_default();
    out.block(format!("Box({where_in}) {{"), "}", |out| {
        let mut bare = element.clone();
        bare.overlay = None;
        view(out, &bare);
        node(out, &over.body);
    });
    true
}

/// The name this language gives a place inside a box.
fn held_as(named: &str) -> &'static str {
    match named {
        "leading" => "CenterStart",
        "trailing" => "CenterEnd",
        "top" => "TopCenter",
        "bottom" => "BottomCenter",
        "topLeading" => "TopStart",
        "topTrailing" => "TopEnd",
        "bottomLeading" => "BottomStart",
        "bottomTrailing" => "BottomEnd",
        _ => "Center",
    }
}

fn view(out: &mut Writer, element: &Element) {
    if covered(out, element) {
        return;
    }
    // What moves when something changes is written around the thing that moves.
    if moved(out, element) {
        return;
    }
    let name = match &element.kind {
        ElementKind::Primitive { primitive } => match primitive {
            Primitive::VStack | Primitive::Scroll => "Column",
            Primitive::HStack => "Row",
            Primitive::ZStack => "Box",
            Primitive::List => "LazyColumn",
            Primitive::Grid => "LazyVerticalGrid",
            Primitive::Divider => "HorizontalDivider",
            Primitive::Progress => "CircularProgressIndicator",
            Primitive::Flow => "WeftFlow",
            Primitive::Image => "WeftImage",
            other => other.name(),
        }
        .to_owned(),
        ElementKind::Component { name } | ElementKind::Extern { name } => name.clone(),
    };

    let mut arguments: Vec<String> = Vec::new();
    if let Some(parts) = inline_text(element) {
        arguments.push(text(parts));
    }
    arguments.extend(handler_arguments(element));
    let mut chain = modifier_chain(element);
    // A Column that scrolls is how Compose spells Weft's scroll container.
    if element.kind.primitive() == Some(Primitive::Scroll) {
        let way = if element
            .attribute("axis")
            .is_some_and(|axis| format!("{axis:?}").contains("horizontal"))
        {
            "horizontal"
        } else {
            "vertical"
        };
        let state = if element.attribute("anchor").is_some() {
            "weftScroll"
        } else {
            "rememberScrollState()"
        };
        chain.insert(0, format!(".{way}Scroll({state})"));
        // The chain hangs off the modifier a caller handed in, which the reader strips back off.
    }
    if !chain.is_empty() {
        arguments.push(format!("modifier = Modifier{}", chain.join("")));
    }
    arguments.extend(named_arguments(element));

    let children: Vec<&Node> = element
        .children
        .iter()
        .filter(|child| !matches!(child, Node::Text { .. }) || inline_text(element).is_none())
        .collect();

    // One line where it fits the width the project writes at, and one argument per line where
    // it does not, which is how Kotlin is laid out by hand.
    let one_line = format!("{name}({})", arguments.join(", "));
    let fits = out.depth() * 4 + one_line.len() + 2 <= 96;

    if children.is_empty() {
        if arguments.is_empty() {
            out.line(format!("{name}()"));
        } else if fits {
            out.line(one_line);
        } else {
            out.line(format!("{name}("));
            out.indented(|out| {
                for argument in &arguments {
                    out.line(format!("{argument},"));
                }
            });
            out.line(")");
        }
        return;
    }

    if arguments.is_empty() {
        out.line(format!("{name} {{"));
    } else if fits {
        out.line(format!("{one_line} {{"));
    } else {
        out.line(format!("{name}("));
        out.indented(|out| {
            for argument in &arguments {
                out.line(format!("{argument},"));
            }
        });
        out.line(") {");
    }
    out.indented(|out| {
        for child in children {
            // A lazy grid's scope holds items: a loop is one already, and every view rides in
            // an `item` of its own, with a choice standing outside the cells it chooses between.
            if element.kind.primitive() == Some(Primitive::Grid) {
                cells(out, child);
            } else {
                node(out, child);
            }
        }
    });
    out.line("}");
}

/// Every attribute an element writes as a named argument, in the order it holds them.
fn named_arguments(element: &Element) -> Vec<String> {
    // A scroll that goes across spaces its children the way a row does.
    let across = element.kind.primitive() == Some(Primitive::Scroll)
        && element
            .attribute("axis")
            .is_some_and(|axis| format!("{axis:?}").contains("horizontal"));
    let row = element.kind.primitive() == Some(Primitive::HStack) || across;
    let component = element.kind.primitive().is_none();
    let mut out = Vec::new();
    for attribute in &element.attributes {
        // Where a scroll opens is said by the arrangement that holds its content at the far end,
        // which is how Compose says it, so it rides with the spacing rather than alone.
        if attribute.name == "anchor" {
            if element.attribute("spacing").is_none() {
                out.push(format!(
                    "{}Arrangement = Arrangement.{}",
                    if row { "horizontal" } else { "vertical" },
                    if row { "End" } else { "Bottom" }
                ));
            }
            continue;
        }
        let as_modifier = modifier_name(&attribute.name).is_some()
            && (!component || ir::placement(&attribute.name));
        if as_modifier
            || attribute.name == "slot"
            || attribute.name == "axis"
            || attribute.name.starts_with("motion")
            || attribute.value.is_empty()
            // Digits held to one width ride the style rather than standing beside it, so the
            // word itself writes nothing of its own here.
            || attribute.name == "digits"
        {
            continue;
        }
        let value = attribute.value.base().expect("a value");
        let written = self::written(&attribute.value);
        out.push(match attribute.name.as_str() {
            "spacing" => {
                let axis = if row {
                    "horizontalArrangement"
                } else {
                    "verticalArrangement"
                };
                // A scroll that opens on its newest line holds its content at the far end, which
                // Compose says as the second argument of the spacing it already has.
                if element.attribute("anchor").is_some() {
                    let held = if row { "End" } else { "Bottom" };
                    format!("{axis} = Arrangement.spacedBy({written}, Alignment.{held})")
                } else {
                    format!("{axis} = Arrangement.spacedBy({written})")
                }
            }
            "align" => {
                let axis = if row {
                    "verticalAlignment"
                } else {
                    "horizontalAlignment"
                };
                format!(
                    "{axis} = Alignment.{}",
                    emit::upper_camel(&written_keyword(value))
                )
            }
            // An image's fit is a name from a fixed set, and Kotlin spells it as an enum member.
            "fit" => format!(
                "fit = WeftFit.{}",
                emit::upper_camel(&written_keyword(value))
            ),
            // How many columns is the platform's own cell count, never a bare number.
            "columns" => format!("columns = GridCells.Fixed({written})"),
            // Digits held to one width are a feature of the face here, so they are written into
            // the style rather than beside it: a text takes no argument of its own for them.
            "type" if element.attribute("digits").is_some() => {
                format!("style = {written}.copy(fontFeatureSettings = \"tnum\")")
            }
            "type" => format!("style = {written}"),
            // A weight is a name from a fixed set, which Kotlin spells against its own enum —
            // one name where it is stated, and both names where it is chosen.
            "weight" => format!("fontWeight = {}", weight_written(value)),
            "foreground" => format!("color = {written}"),
            "line-limit" => format!("maxLines = {written}"),
            "line-spacing" => format!("lineHeight = {written}"),
            "tracking" => format!("letterSpacing = {written}"),
            other => format!("{} = {written}", emit::lower_camel(other)),
        });
    }
    out
}

/// The text an element writes as its first argument rather than as a child.
fn inline_text(element: &Element) -> Option<&[TextPart]> {
    if element.kind.primitive() != Some(Primitive::Text) {
        return None;
    }
    match element.children.first() {
        Some(Node::Text { parts, .. }) => Some(parts),
        _ => None,
    }
}

/// The modifier an attribute is written as, where it is written as one.
/// Write the motion around an element that has one, and say whether there was one.
fn moved(out: &mut Writer, element: &Element) -> bool {
    let Some((value, between)) = motion(element) else {
        return false;
    };
    let mut inner = element.clone();
    inner
        .attributes
        .retain(|attribute| !attribute.name.starts_with("motion"));
    out.line(format!(
        "AnimatedContent(targetState = {value}, transitionSpec = {{ {between} }}, label = \"motion\") {{ _ ->"
    ));
    out.indented(|out| view(out, &inner));
    out.line("}");
    true
}

/// What moves when something changes, written around the thing that moves.
fn motion(element: &Element) -> Option<(String, String)> {
    let duration = element.attribute("motion")?;
    let moved = element
        .attribute("motion-value")
        .map_or_else(|| "Unit".to_owned(), |value| written(&value.value));
    let spec = format!("tween(({}).toInt())", written(&duration.value));
    Some((
        moved,
        format!("fadeIn({spec}) togetherWith fadeOut({spec})"),
    ))
}

fn modifier_name(name: &str) -> Option<&'static str> {
    match name {
        "padding" => Some("padding"),
        // Compose names the side inside the call: `.padding(top = 8.dp)`.
        "padding-top" => Some("padding-top"),
        "padding-bottom" => Some("padding-bottom"),
        "padding-leading" => Some("padding-leading"),
        "padding-trailing" => Some("padding-trailing"),
        "padding-x" => Some("padding-x"),
        "padding-y" => Some("padding-y"),
        "border" => Some("border"),
        // The width it is drawn at and how long each dash is both ride with the colour they
        // draw, so neither is ever a modifier of its own.
        "border-width" => Some("border-width"),
        "border-dash" => Some("border-dash"),
        "background" => Some("background"),
        "opacity" => Some("alpha"),
        "rotation" => Some("rotate"),
        "scale" => Some("scale"),
        // Both axes ride one modifier, and so do the three parts of a shadow.
        "nudge-x" | "nudge-y" => Some("offset"),
        "shadow" | "shadow-radius" => Some("shadow"),
        "radius" | "radius-top" | "radius-bottom" => Some("clip"),
        "aspect" => Some("aspectRatio"),
        // A share of the parent is how far the fill goes, which Compose takes as a fraction of
        // it. Written as an argument it named a parameter no composable has.
        "width-share" => Some("fillMaxWidth"),
        "height-share" => Some("fillMaxHeight"),
        "width" => Some("width"),
        "height" => Some("height"),
        _ => None,
    }
}

/// Every modifier the element carries, in the order a reader reads them back.
/// How far an element is nudged, on both axes, as the one modifier Compose says it with.
///
/// The units go on the whole of what says how far, not on the end of it: a value that is one thing
/// or another put `.dp` on only the last branch, and a value worked out put it on the last term, so
/// `run / 2 - through * run` became a number times a length. Anything but a single term is
/// bracketed, which is the only thing that holds for both.
fn nudged(element: &Element) -> String {
    let at = |name: &str| {
        element.attribute(name).map_or_else(
            || "0".to_owned(),
            |found| {
                let written = self::written(&found.value);
                if written
                    .trim_start_matches('-')
                    .contains(['+', '-', '*', '/', ' '])
                {
                    format!("({written})")
                } else {
                    written
                }
            },
        )
    };
    format!(
        ".offset(x = {}.dp, y = {}.dp)",
        at("nudge-x"),
        at("nudge-y")
    )
}

/// How wide or how tall, as the modifier Compose says it with.
fn sized(width: &Width, tall: bool) -> String {
    match width {
        Width::Fit => String::new(),
        Width::Fill if tall => ".fillMaxHeight()".to_owned(),
        Width::Fill => ".fillMaxWidth()".to_owned(),
        Width::FillWhen { when } if tall => format!(
            ".then(if ({}) Modifier.fillMaxHeight() else Modifier)",
            expression(when, KOTLIN)
        ),
        Width::FillWhen { when } => format!(
            ".then(if ({}) Modifier.fillMaxWidth() else Modifier)",
            expression(when, KOTLIN)
        ),
        Width::Max { limit } if tall => format!(".heightIn(max = {}.dp)", emit::number(*limit)),
        Width::Max { limit } => format!(".widthIn(max = {}.dp)", emit::number(*limit)),
        Width::GivenMax { value } if tall => {
            format!(".heightIn(max = ({}).dp)", expression(value, KOTLIN))
        }
        Width::GivenMax { value } => format!(".widthIn(max = ({}).dp)", expression(value, KOTLIN)),
        Width::Fixed { value } if tall => format!(".height({}.dp)", emit::number(*value)),
        Width::Fixed { value } => format!(".width({}.dp)", emit::number(*value)),
        // Worked out as it draws, so the units are put on the value rather than a number.
        Width::Given { value } if tall => format!(".height(({}).dp)", expression(value, KOTLIN)),
        Width::Given { value } => format!(".width(({}).dp)", expression(value, KOTLIN)),
    }
}

/// Rounded at one end only names both of that end's corners with the same value.
fn one_end(said: &str, written: &str) -> String {
    let (one, other) = if said == "radius-top" {
        ("topStart", "topEnd")
    } else {
        ("bottomStart", "bottomEnd")
    };
    format!(".clip(RoundedCornerShape({one} = {written}, {other} = {written}))")
}

fn modifier_chain(element: &Element) -> Vec<String> {
    let mut out = Vec::new();
    let component = element.kind.primitive().is_none();
    for attribute in &element.attributes {
        // A component takes what it declares as an argument of its own; only what is said around
        // an element is written as a modifier on it.
        if component && !ir::placement(&attribute.name) {
            continue;
        }
        let Some(modifier) = modifier_name(&attribute.name) else {
            continue;
        };
        if modifier == "border-width" || modifier == "border-dash" {
            continue;
        }
        // Both axes of a nudge ride one modifier, and so do the three parts of a shadow, so each
        // is written once by the part that comes first.
        if (attribute.name == "nudge-y" && element.attribute("nudge-x").is_some())
            || attribute.name == "shadow-radius" && element.attribute("shadow").is_some()
        {
            continue;
        }
        let Some(value) = attribute.value.base() else {
            continue;
        };
        if let Value::Width { width } = value {
            out.push(sized(width, attribute.name == "height"));
            continue;
        }
        let written = self::written(&attribute.value);
        out.push(match modifier {
            "clip" if attribute.name != "radius" => one_end(&attribute.name, &written),
            "clip" => format!(".clip(RoundedCornerShape({written}))"),
            // Compose takes a share of the fill as a Float, and a bare number there is a Double.
            // Compose takes a share of the fill, a fraction and a turn's degrees as Floats, and a
            // bare number in any of those places is a Double. The `f` belongs to a literal only:
            // appended to anything worked out, it ran into the last name in the expression and made
            // a word nothing declares.
            "fillMaxWidth" | "fillMaxHeight" | "alpha" | "rotate"
                if written.parse::<f64>().is_ok() =>
            {
                format!(".{modifier}({written}f)")
            }
            "fillMaxWidth" | "fillMaxHeight" | "alpha" | "rotate" => {
                format!(".{modifier}(({written}).toFloat())")
            }
            "offset" => nudged(element),
            // Compose takes how far a shadow spreads as an elevation and tints the lights it casts.
            "shadow" => {
                let at = |name: &str, fallback: &str| {
                    element
                        .attribute(name)
                        .map_or_else(|| fallback.to_owned(), |found| self::written(&found.value))
                };
                let shape = element.attribute("radius").map_or_else(
                    || "RectangleShape".to_owned(),
                    |radius| format!("RoundedCornerShape({})", self::written(&radius.value)),
                );
                let spread = at("shadow-radius", "0");
                let colour = at("shadow", "WeftColor.ink");
                format!(
                    ".shadow(elevation = {spread}.dp, shape = {shape}, \
                     ambientColor = {colour}, spotColor = {colour})"
                )
            }
            "border" => bordered(element, &written),
            side if side.starts_with("padding-") => {
                format!(".padding({} = {written})", kotlin_edge(side))
            }
            other => format!(".{other}({written})"),
        });
    }
    if element.a11y.hidden {
        out.push(".clearAndSetSemantics {}".to_owned());
        out.retain(|modifier| !modifier.is_empty());
        return out;
    }
    let body = announced(element);
    let inside = if body.is_empty() {
        String::new()
    } else {
        format!(" {} ", body.join("; "))
    };
    if element.a11y.merge_children {
        out.push(format!(".semantics(mergeDescendants = true) {{{inside}}}"));
    } else if !inside.is_empty() {
        out.push(format!(".semantics {{{inside}}}"));
    }
    out.retain(|modifier| !modifier.is_empty());
    out
}

/// An attribute's value, as one expression even when it differs by width class.
fn written(value: &Responsive<Value>) -> String {
    if value.is_uniform() {
        return value.base().map_or_else(|| "null".to_owned(), value_text);
    }
    let arms: Vec<String> = value
        .entries()
        .map(|(class, value)| format!("{} = {}", class.as_str(), value_text(value)))
        .collect();
    format!("weftWidth.pick({})", arms.join(", "))
}

/// The hairline's width, which rides with the colour rather than standing on its own.
/// A hairline, which Compose puts the width before the colour of.
///
/// Compose's own edge is solid, so a dashed one is the drawn edge the support file holds, and it
/// takes the corner it follows as well.
/// What the element tells assistive technology, as the assignments inside a semantics block.
fn announced(element: &Element) -> Vec<String> {
    let mut body: Vec<String> = Vec::new();
    if let Some(label) = &element.a11y.label {
        body.push(format!("contentDescription = {}", value_text(label)));
    }
    // What it reads as right now, which Compose says with a state rather than a description.
    if let Some(value) = &element.a11y.value {
        body.push(format!("stateDescription = {}", value_text(value)));
    }
    // A hint is what activating the element does, which TalkBack reads from the action's label.
    if let Some(hint) = &element.a11y.hint {
        body.push(format!(
            "onClick(label = {}, action = null)",
            value_text(hint)
        ));
    }
    if element.a11y.heading {
        body.push("heading()".to_owned());
    }
    if let Some(selected) = &element.a11y.selected {
        body.push(format!("selected = {}", value_text(selected)));
    }
    // Where this falls in the order a reader walks the screen: an index is read inside a group,
    // so the element saying one is one.
    if let Some(order) = &element.a11y.order {
        body.push("isTraversalGroup = true".to_owned());
        body.push(format!("traversalIndex = {}f", value_text(order)));
    }
    body
}

fn bordered(element: &Element, colour: &str) -> String {
    let width = border_width(element);
    match element.attribute("border-dash") {
        Some(dash) => format!(
            ".weftDashedBorder({width}.dp, {colour}, {}, {}.dp)",
            element
                .attribute("radius")
                .map_or_else(|| "0.dp".to_owned(), |radius| written(&radius.value)),
            written(&dash.value)
        ),
        None => format!(".border({width}.dp, {colour})"),
    }
}

fn border_width(element: &Element) -> String {
    element
        .attribute("border-width")
        .map_or_else(|| "1".to_owned(), |found| written(&found.value))
}

/// A value as the Kotlin expression that reads back as it.
fn value_text(value: &Value) -> String {
    match value {
        Value::Token { token } => KOTLIN.token_name(&token.written()),
        Value::Expr { expr } => expression(expr, KOTLIN),
        Value::Keyword { keyword } => quoted(keyword, KOTLIN),
        Value::Width { width } => match width {
            Width::Fit => "Modifier".to_owned(),
            Width::Fill => "Modifier.fillMaxWidth()".to_owned(),
            Width::FillWhen { when } => format!(
                "if ({}) Modifier.fillMaxWidth() else Modifier",
                expression(when, KOTLIN)
            ),
            Width::Max { limit } => format!("Modifier.widthIn(max = {}.dp)", emit::number(*limit)),
            Width::GivenMax { value } => {
                format!("Modifier.widthIn(max = ({}).dp)", expression(value, KOTLIN))
            }
            Width::Fixed { value } => format!("Modifier.width({}.dp)", emit::number(*value)),
            Width::Given { value } => {
                format!("Modifier.width(({}).dp)", expression(value, KOTLIN))
            }
        },
    }
}

/// The word a keyword value holds, for an alignment that is written as a name.
/// A weight, in Kotlin's own spelling: `FontWeight.SemiBold`, or a choice between two of them.
fn weight_written(value: &Value) -> String {
    match value {
        Value::Expr { expr } => weight_expr(expr),
        other => format!("FontWeight.{}", compose_weight(&written_keyword(other))),
    }
}

/// The same, reading into a conditional's arms.
fn weight_expr(expr: &Expr) -> String {
    match expr {
        Expr::Keyword { keyword, .. } => format!("FontWeight.{}", compose_weight(keyword)),
        Expr::Conditional {
            condition,
            then,
            otherwise,
            ..
        } => format!(
            "if ({}) {} else {}",
            expression(condition, KOTLIN),
            weight_expr(then),
            weight_expr(otherwise)
        ),
        other => expression(other, KOTLIN),
    }
}

/// What Compose calls one weight.
fn compose_weight(name: &str) -> &'static str {
    match name {
        "thin" => "Thin",
        "ultraLight" => "ExtraLight",
        "light" => "Light",
        "medium" => "Medium",
        "semibold" => "SemiBold",
        "bold" => "Bold",
        "heavy" => "ExtraBold",
        "black" => "Black",
        _ => "Normal",
    }
}

fn written_keyword(value: &Value) -> String {
    match value {
        Value::Keyword { keyword } => keyword.clone(),
        other => value_text(other),
    }
}

/// What a handler does, as the lambda a control takes.
fn action(action: &Action) -> String {
    match action {
        Action::Emit { event, args } => {
            let written: Vec<String> = args.iter().map(|arg| expression(arg, KOTLIN)).collect();
            format!(
                "{{ on{}({}) }}",
                emit::upper_camel(event),
                written.join(", ")
            )
        }
        Action::SetState { name, value } => {
            format!("{{ {name} = {} }}", expression(value, KOTLIN))
        }
        Action::ToggleState { name } => format!("{{ {name} = !{name} }}"),
    }
}

/// Text as the literal or the template a reader reads back.
fn text(parts: &[TextPart]) -> String {
    match parts {
        [TextPart::Literal { text }] => quoted(text, KOTLIN),
        [TextPart::Interpolation { expr }] => expression(expr, KOTLIN),
        many => {
            let inner: String = many
                .iter()
                .map(|part| match part {
                    TextPart::Literal { text } => text.clone(),
                    TextPart::Interpolation { expr } => {
                        format!("${{{}}}", expression(expr, KOTLIN))
                    }
                })
                .collect();
            format!("\"{inner}\"")
        }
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

/// A type whose innermost part is the named enum, keeping any list or optional around it.
fn named_type(ty: &Type, name: &str) -> String {
    match ty {
        Type::List { of } => format!("List<{}>", named_type(of, name)),
        Type::Optional { of } => format!("{}?", named_type(of, name)),
        _ => name.to_owned(),
    }
}

/// A Weft type as the Kotlin a person writes.
fn kotlin_type(ty: &Type) -> String {
    match ty {
        // An enum crosses the boundary as the text of its case, which is what the reader reads.
        Type::Text | Type::Enum { .. } => "String".to_owned(),
        Type::Int => "Int".to_owned(),
        Type::Number => "Double".to_owned(),
        Type::Bool => "Boolean".to_owned(),
        Type::Model { name, .. } => name.clone(),
        Type::Token { kind } => kind.in_kotlin().to_owned(),
        Type::List { of } => format!("List<{}>", kotlin_type(of)),
        Type::Optional { of } => format!("{}?", kotlin_type(of)),
        Type::Callback { params } => {
            let parameters: Vec<String> = params.iter().map(kotlin_type).collect();
            format!("({}) -> Unit", parameters.join(", "))
        }
    }
}

/// The Compose edge a Weft padding attribute names.
fn kotlin_edge(name: &str) -> &'static str {
    match name {
        "padding-top" => "top",
        "padding-bottom" => "bottom",
        "padding-leading" => "start",
        "padding-trailing" => "end",
        "padding-y" => "vertical",
        _ => "horizontal",
    }
}

/// A control takes one click and may take a second; a component takes a callback per event it
/// declares.
fn handler_arguments(element: &Element) -> Vec<String> {
    if element.kind.primitive().is_some() {
        let mut out = Vec::new();
        if let Some(handler) = element.handler("tap") {
            out.push(format!("onClick = {}", action(&handler.action)));
        }
        if let Some(handler) = element.handler("double-tap") {
            out.push(format!("onDoubleClick = {}", action(&handler.action)));
        }
        out
    } else {
        element
            .handlers
            .iter()
            .map(|handler| {
                format!(
                    "on{} = {}",
                    emit::upper_camel(&handler.event),
                    action(&handler.action)
                )
            })
            .collect()
    }
}
