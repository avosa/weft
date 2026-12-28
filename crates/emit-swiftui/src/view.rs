//! Writing a Weft view tree as `SwiftUI`.

use emit::{TokenNames, Writer, camel_from_kebab, number, quoted};
use ir::{
    Accessibility, Action, Attribute, Element, Expr, Node, Primitive, Responsive, TextPart, Value,
    Width,
};
use pass::Adapters;

use crate::expr;

/// Everything writing a view needs beyond the tree itself.
pub struct View<'a> {
    /// What each component name becomes on iOS.
    pub adapters: &'a Adapters,
    /// Every token, so one that varies by width class is read as a function of it.
    pub tokens: &'a tokens::TokenSet,
    /// Every other component the project holds, so a call to one matches its signature.
    pub siblings: &'a [ir::Component],
    /// Every prop and derived value that may be absent, so text drawn from one falls back.
    pub optionals: &'a [String],
    /// The names that already hold text, so drawing one needs no interpolation around it.
    pub texts: &'a [String],
}

impl View<'_> {
    /// A run of text, with whatever may be absent in it falling back to nothing.
    fn text(&self, parts: &[TextPart]) -> String {
        text_literal(parts, self.optionals, self.texts)
    }

    /// Write one node and the modifiers on it.
    pub fn node(&self, w: &mut Writer, node: &Node) {
        match node {
            Node::Element { element } => self.element(w, element),
            Node::Text { parts, .. } => w.line(self.text(parts)),
            Node::Conditional {
                branches, fallback, ..
            } => {
                for (i, branch) in branches.iter().enumerate() {
                    let keyword = if i == 0 { "if" } else { "} else if" };
                    w.line(format!("{keyword} {} {{", expr::write(&branch.condition)));
                    w.indented(|w| self.node(w, &branch.body));
                }
                match fallback {
                    Some(fallback) => {
                        w.line("} else {");
                        w.indented(|w| self.node(w, fallback));
                        w.line("}");
                    }
                    None => w.line("}"),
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
                let identity = key_path(key, item);
                match index {
                    Some(index) => {
                        w.line(format!(
                            "ForEach(Array({}.enumerated()), id: \\.offset) {{ {index}, {item} in",
                            expr::write(list)
                        ));
                    }
                    None => {
                        w.line(format!(
                            "ForEach({}, id: {identity}) {{ {item} in",
                            expr::write(list)
                        ));
                    }
                }
                w.indented(|w| self.node(w, body));
                w.line("}");
            }
            Node::Adaptive {
                arms, by_window, ..
            } => {
                // A component that asked for the window is handed it by a second reader, and the
                // switch has to be over that one.
                let read = if *by_window {
                    "weftWindowWidth"
                } else {
                    "weftWidth"
                };
                w.line(format!("switch {read} {{"));
                // Every class gets a case, grouped by the arm it inherits, so a class between
                // two written arms draws the smaller one rather than nothing.
                for (classes, body) in arms.groups() {
                    let names: Vec<String> = classes
                        .iter()
                        .map(|class| format!(".{}", class.as_str()))
                        .collect();
                    w.line(format!("case {}:", names.join(", ")));
                    w.indented(|w| self.node(w, body));
                }
                w.line("}");
            }
            Node::Fragment { children, .. } => {
                w.line("Group {");
                w.indented(|w| {
                    for child in children {
                        self.node(w, child);
                    }
                });
                w.line("}");
            }
        }
    }

    /// Write one element, its children and its modifiers.
    fn element(&self, w: &mut Writer, element: &Element) {
        if let Some(primitive) = element.kind.primitive() {
            let modifiers = self.modifiers(element);
            self.primitive(w, element, primitive, &modifiers);
        } else {
            // A registered component takes what it declares as arguments. Everything Weft says
            // about the box around it — where it sits, how big it is, what is drawn under and
            // over it — is a modifier, exactly as it is on a primitive. Passing those in as
            // arguments named a parameter the component does not have; letting its own props
            // reach the modifier list named a modifier nothing has.
            let mut around = element.clone();
            around
                .attributes
                .retain(|attribute| ir::placement(&attribute.name));
            self.component(w, element, &self.modifiers(&around));
        }
    }

    /// A primitive, in the real `SwiftUI` component it maps to.
    fn primitive(
        &self,
        w: &mut Writer,
        element: &Element,
        primitive: Primitive,
        modifiers: &[String],
    ) {
        match primitive {
            Primitive::VStack | Primitive::HStack | Primitive::ZStack => {
                let name = match primitive {
                    Primitive::VStack => "VStack",
                    Primitive::HStack => "HStack",
                    _ => "ZStack",
                };
                let mut arguments = Vec::new();
                if let Some(alignment) = element.attribute("align") {
                    arguments.push(format!("alignment: .{}", keyword_of(alignment)));
                }
                if primitive != Primitive::ZStack
                    && let Some(spacing) = element.attribute("spacing")
                {
                    arguments.push(format!("spacing: {}", self.value(spacing)));
                }
                let head = if arguments.is_empty() {
                    format!("{name} {{")
                } else {
                    format!("{name}({}) {{", arguments.join(", "))
                };
                self.container(w, element, &head, "}", modifiers);
            }
            Primitive::Text => {
                let content = element
                    .children
                    .iter()
                    .find_map(|child| match child {
                        Node::Text { parts, .. } => Some(self.text(parts)),
                        _ => None,
                    })
                    .unwrap_or_else(|| quoted(""));
                Self::leaf(w, &format!("Text({content})"), modifiers);
            }
            Primitive::Image => {
                let source = element
                    .attribute("url")
                    .map(|a| format!("url: {}", self.value(a)))
                    .or_else(|| {
                        element
                            .attribute("name")
                            .map(|a| format!("name: {}", self.value(a)))
                    })
                    .unwrap_or_else(|| "name: \"\"".to_owned());
                let fit = element
                    .attribute("fit")
                    .map(|a| format!(", fit: .{}", keyword_of(a)))
                    .unwrap_or_default();
                Self::leaf(w, &format!("WeftImage({source}{fit})"), modifiers);
            }
            Primitive::Button => {
                let action = element
                    .handler("tap")
                    .map_or_else(|| "{}".to_owned(), |handler| action_body(&handler.action));
                // The label is named rather than trailing: with an action closure beside it,
                // a trailing closure is ambiguous against `Button(role:action:)`.
                // Weft draws a button's look itself, so the system style, which tints whatever
                // is inside with the accent colour, is never what was asked for.
                let mut styled = vec![".buttonStyle(.plain)".to_owned()];
                styled.extend_from_slice(modifiers);
                self.container(
                    w,
                    element,
                    &format!("Button(action: {action}, label: {{"),
                    "})",
                    &styled,
                );
            }
            Primitive::List => self.container(w, element, "List {", "}", modifiers),
            // A grid of equal columns. `SwiftUI` spells the columns as a list of items, so the
            // one number a catalogue cares about is repeated into that list.
            Primitive::Grid => {
                let columns = element
                    .attribute("columns")
                    .map_or_else(|| "2".to_owned(), |value| self.value(value));
                let spacing = element
                    .attribute("spacing")
                    .map_or_else(|| "0".to_owned(), |value| self.value(value));
                let head = format!(
                    "LazyVGrid(columns: Array(repeating: GridItem(.flexible(), spacing: \
                     {spacing}), count: {columns}), spacing: {spacing}) {{"
                );
                self.container(w, element, &head, "}", modifiers);
            }
            Primitive::Scroll => self.scroll(w, element, modifiers),
            // The children a caller passed, which `SwiftUI` takes as a view-building property.
            Primitive::Slot => {
                // A slot the caller fills once per item takes that item's place with it, and a
                // slot with a name is its own property, filled on its own at the call site.
                let call = if let Some(name) = element.slot_name() {
                    format!("{name}()")
                } else {
                    element.attribute("index").map_or_else(
                        || "content".to_owned(),
                        |index| format!("content({})", self.value(index)),
                    )
                };
                Self::leaf(w, &call, modifiers);
            }
            Primitive::Spacer => Self::leaf(w, "Spacer()", modifiers),
            Primitive::Divider => Self::leaf(w, "Divider()", modifiers),
        }
    }

    /// One of the three ways something is placed where the layout did not put it, or given depth.
    fn placed(&self, element: &Element, attribute: &ir::Attribute) -> String {
        match attribute.name.as_str() {
            "rotation" => format!(".rotationEffect(.degrees({}))", self.value(attribute)),
            "shadow" => self.shadowed(element, attribute),
            _ => self.nudged(element),
        }
    }

    /// How far something sits from where the layout put it, on both axes at once.
    fn nudged(&self, element: &Element) -> String {
        let at = |name: &str| {
            element.attribute(name).map_or_else(
                || "0".to_owned(),
                |found| Self::measured(&self.value(found)),
            )
        };
        format!(".offset(x: {}, y: {})", at("nudge-x"), at("nudge-y"))
    }

    /// The depth under something: a colour, how far it spreads, and how far down it falls.
    fn shadowed(&self, element: &Element, colour: &ir::Attribute) -> String {
        let at = |name: &str, fallback: &str| {
            element
                .attribute(name)
                .map_or_else(|| fallback.to_owned(), |found| self.value(found))
        };
        format!(
            ".shadow(color: {}, radius: {})",
            self.value(colour),
            at("shadow-radius", "0")
        )
    }

    /// A scroll, and where it opens.
    ///
    /// At the top it stays where the reader left it; at the bottom it opens on the newest line and
    /// follows it as more arrive, which is what a live room's lane is.
    fn scroll(&self, w: &mut Writer, element: &Element, modifiers: &[String]) {
        let axis = element
            .attribute("axis")
            .map(|a| format!("(.{})", keyword_of(a)))
            .unwrap_or_default();
        let mut modifiers = modifiers.to_vec();
        if let Some(anchor) = element.attribute("anchor") {
            modifiers.push(format!(".defaultScrollAnchor(.{})", keyword_of(anchor)));
        }
        self.container(w, element, &format!("ScrollView{axis} {{"), "}", &modifiers);
    }

    /// A registered component or an extern, in whatever it was declared as on iOS.
    fn component(&self, w: &mut Writer, element: &Element, modifiers: &[String]) {
        let name = element.kind.name();
        let symbol = self
            .adapters
            .get(name)
            .and_then(|adapter| adapter.symbol(&ir::Target::known(ir::Target::IOS)))
            .unwrap_or(name);
        let mut arguments: Vec<String> = element
            .attributes
            .iter()
            .filter(|attribute| !ir::placement(&attribute.name))
            .map(|attribute| {
                format!(
                    "{}: {}",
                    camel_from_kebab(&attribute.name),
                    self.value(attribute)
                )
            })
            .collect();
        // A component declares its events as callbacks, so a handler on one is an argument. A
        // callback that carries a payload still takes it, even where the parent ignores it:
        // Swift has no implicit argument to leave out.
        arguments.extend(element.handlers.iter().map(|handler| {
            let payload = self
                .siblings
                .iter()
                .find(|sibling| sibling.name == *name)
                .and_then(|sibling| sibling.event(&handler.event))
                .map_or(0, |event| event.params.len());
            let ignored: Vec<&str> = (0..payload).map(|_| "_").collect();
            let body = action_body(&handler.action);
            let body = if payload == 0 {
                body
            } else {
                let inner = body.trim_start_matches('{').trim_end_matches('}').trim();
                format!("{{ {} in {inner} }}", ignored.join(", "))
            };
            format!("on{}: {body}", emit::upper_camel(&handler.event))
        }));
        let head = format!("{symbol}({})", arguments.join(", "));
        if element.children.is_empty() {
            Self::leaf(w, &head, modifiers);
        } else {
            self.container(w, element, &format!("{head} {{"), "}", modifiers);
        }
    }

    /// Write an element that takes children, then close it and apply its modifiers.
    fn container(
        &self,
        w: &mut Writer,
        element: &Element,
        head: &str,
        close: &str,
        modifiers: &[String],
    ) {
        crate::wrap::call(w, head);
        w.indented(|w| {
            for child in &element.children {
                // A `Text`'s own content is written into the call, not as a child view.
                if element.kind.primitive() == Some(Primitive::Text)
                    && matches!(child, Node::Text { .. })
                {
                    continue;
                }
                self.node(w, child);
            }
        });
        w.line(close);
        if !modifiers.is_empty() {
            w.indented(|w| {
                for modifier in modifiers {
                    crate::wrap::call(w, modifier);
                }
            });
        }
    }

    /// Write an element with no children, then its modifiers.
    fn leaf(w: &mut Writer, head: &str, modifiers: &[String]) {
        if modifiers.is_empty() {
            crate::wrap::call(w, head);
            return;
        }
        crate::wrap::call(w, head);
        w.indented(|w| {
            for modifier in modifiers {
                crate::wrap::call(w, modifier);
            }
        });
    }

    /// A length as `SwiftUI` takes one.
    ///
    /// Swift coerces a literal to the type a modifier wants, and refuses to coerce anything else:
    /// a nudge of `-(8 * at)` over a loop's own index is an `Int`, and `offset` takes a
    /// `CGFloat`. A literal is left exactly as written: a conversion around a constant reads as
    /// doubt about a number nobody doubts.
    fn measured(value: &str) -> String {
        let literal = !value.is_empty()
            && value
                .chars()
                .all(|c| c.is_ascii_digit() || c == '.' || c == '-' || c == '+');
        if literal {
            value.to_owned()
        } else {
            format!("CGFloat({value})")
        }
    }

    /// A hairline drawn over the element in the same shape its corners have, so a rounded card
    /// gets a rounded edge rather than a square one over round corners.
    ///
    /// An edge drawn in dashes says the shape of something that is not there yet, which a solid
    /// one would read as a thing in its own right.
    /// Rounded at one end only, which is the shape of anything rising from an edge: the corners it
    /// meets the screen at stay square, because a corner there would show the screen through it.
    fn one_end(&self, said: &str, attribute: &ir::Attribute) -> String {
        let held = self.value(attribute);
        let (one, other) = if said == "radius-top" {
            ("topLeadingRadius", "topTrailingRadius")
        } else {
            ("bottomLeadingRadius", "bottomTrailingRadius")
        };
        format!(".clipShape(.rect({one}: {held}, {other}: {held}))")
    }

    fn bordered(&self, element: &Element, attribute: &Attribute) -> String {
        let width = element
            .attribute("border-width")
            .map_or_else(|| "1".to_owned(), |found| self.value(found));
        let shape = element.attribute("radius").map_or_else(
            || "Rectangle()".to_owned(),
            |radius| format!("RoundedRectangle(cornerRadius: {})", self.value(radius)),
        );
        let style = element.attribute("border-dash").map_or_else(
            || format!("lineWidth: {width}"),
            |dash| {
                let length = self.value(dash);
                format!("style: StrokeStyle(lineWidth: {width}, dash: [{length}])")
            },
        );
        format!(
            ".overlay({shape}.stroke({}, {style}))",
            self.value(attribute)
        )
    }

    /// Every modifier an element's attributes and accessibility ask for, in a stable order.
    fn modifiers(&self, element: &Element) -> Vec<String> {
        let mut out = Vec::new();
        // A share of the parent is held back to the end of the chain: a fill written after it would
        // paint the whole width the share measured against rather than the share of it.
        let mut share: Option<String> = None;
        let interactive = element
            .kind
            .primitive()
            .is_some_and(Primitive::is_interactive);

        // A stack takes its alignment in its own call; a paragraph takes it as a modifier, so the
        // same word is written in two places depending on what carries it.
        let text = element.kind.primitive() == Some(Primitive::Text);

        for attribute in &element.attributes {
            match attribute.name.as_str() {
                "align" if text => {
                    out.push(format!(
                        ".multilineTextAlignment(.{})",
                        keyword_of(attribute)
                    ));
                }
                // Already written into the element's own call, or riding with another attribute.
                // Said in the call rather than as a modifier, or said by something else: the
                // value a motion follows rides with the motion itself.
                "spacing" | "align" | "url" | "name" | "fit" | "axis" | "anchor" | "key"
                | "slot" | "index" | "columns" | "border-width" | "border-dash"
                | "motion-value" | "shadow-radius" => {}
                "padding" => out.push(format!(".padding({})", self.value(attribute))),
                // One side, or a pair of them, each named as `SwiftUI` names it.
                "padding-top" | "padding-bottom" | "padding-leading" | "padding-trailing"
                | "padding-x" | "padding-y" => out.push(format!(
                    ".padding(.{}, {})",
                    swift_edge(&attribute.name),
                    self.value(attribute)
                )),
                "background" => {
                    out.push(format!(".background({})", self.value(attribute)));
                }
                "foreground" | "color" => {
                    out.push(format!(".foregroundStyle({})", self.value(attribute)));
                }
                "type" | "text-style" => {
                    out.push(format!(".weftType({})", self.value(attribute)));
                }
                "line-limit" => out.push(format!(".lineLimit({})", self.value(attribute))),
                "line-spacing" => out.push(format!(".lineSpacing({})", self.value(attribute))),
                "tracking" => out.push(format!(".tracking({})", self.value(attribute))),
                "aspect" => out.push(format!(
                    ".aspectRatio({}, contentMode: .fill)",
                    self.value(attribute)
                )),
                "radius" | "corner-radius" => {
                    out.push(format!(
                        ".clipShape(.rect(cornerRadius: {}))",
                        self.value(attribute)
                    ));
                }
                said @ ("radius-top" | "radius-bottom") => {
                    out.push(self.one_end(said, attribute));
                }
                // A hairline is drawn over the element in the same shape its corners have, so a
                // rounded card gets a rounded edge rather than a square one over round corners.
                "border" => out.push(self.bordered(element, attribute)),
                "opacity" => out.push(format!(".opacity({})", self.value(attribute))),
                // Where it is drawn relative to where the layout put it, and the depth under it.
                // Both axes of a nudge ride one modifier, so the first of them writes it.
                // The second axis of a nudge says nothing: the first already wrote both.
                "nudge-y" if element.attribute("nudge-x").is_some() => {}
                "scale" => out.push(format!(".scaleEffect({})", self.value(attribute))),
                "rotation" | "nudge-x" | "nudge-y" | "shadow" => {
                    out.push(self.placed(element, attribute));
                }

                // What moves when something changes. The value rides with it, because SwiftUI
                // animates a change rather than a view.
                "motion" => {
                    let moved = element
                        .attribute("motion-value")
                        .map_or_else(String::new, |value| self.value(value));
                    out.push(format!(
                        ".animation(.easeInOut(duration: {}), value: {moved})",
                        self.value(attribute)
                    ));
                }
                // One word heavier than its line. The weight names are `SwiftUI`'s own, which is
                // the vocabulary a Weft source is written in.
                // One weight is one name; a weight that depends on a value is a choice between
                // two names, which SwiftUI reads in the same position.
                "weight" => out.push(format!(".fontWeight({})", chosen(attribute))),
                "visible" => {
                    // `v-show` keeps the element in the tree and hides it, as it does on the web.
                    out.push(format!(".opacity({} ? 1 : 0)", self.value(attribute)));
                }
                // A control that is there but cannot be acted on. It is said here and not left to
                // the app because whether a row answers is part of what the row says: a seat
                // already taken is drawn, and drawn unreachable, in one place.
                "disabled" => out.push(format!(".disabled({})", self.value(attribute))),
                "width" => out.extend(self.width(attribute, interactive)),
                // A share of the parent. This platform has no fraction of its own, and
                // `containerRelativeFrame` reads the nearest scroll view or window rather than
                // the stack a view sits in — nested, it sized a bar against the whole screen. The
                // support file measures the parent instead, once, behind the view.
                "width-share" => {
                    share = Some(format!(".weftWidthShare({})", self.value(attribute)));
                }
                "height-share" => {
                    share = Some(format!(".weftHeightShare({})", self.value(attribute)));
                }
                "height" => out.extend(self.height(attribute)),
                other => out.push(format!(
                    ".{}({})",
                    camel_from_kebab(other),
                    self.value(attribute)
                )),
            }
        }

        if interactive && !element.attributes.iter().any(|a| a.name == "width") {
            // The platform minimum, so a control is never smaller than a finger.
            out.push(".frame(minWidth: 44, minHeight: 44)".to_owned());
        }

        out.extend(share);
        out.extend(accessibility(&element.a11y, self.optionals));
        out
    }

    /// The frame an element's width asks for.
    fn width(&self, attribute: &Attribute, interactive: bool) -> Vec<String> {
        let mut out = Vec::new();
        let minimum = if interactive { ", minHeight: 44" } else { "" };
        match attribute.value.base() {
            Some(Value::Width { width }) => match width {
                Width::Fit => {}
                Width::Fill => out.push(format!(".frame(maxWidth: .infinity{minimum})")),
                // A maximum of nothing is the platform's own word for "as wide as its content".
                Width::FillWhen { when } => out.push(format!(
                    ".frame(maxWidth: {} ? .infinity : nil{minimum})",
                    crate::expr::write(when)
                )),
                Width::Max { limit } => {
                    out.push(format!(".frame(maxWidth: {}{minimum})", number(*limit)));
                }
                Width::GivenMax { value } => {
                    out.push(format!(
                        ".frame(maxWidth: {}{minimum})",
                        crate::expr::write(value)
                    ));
                }
                Width::Fixed { value } => {
                    out.push(format!(".frame(width: {}{minimum})", number(*value)));
                }
                // Worked out as it draws, so what is written is the value rather than a number.
                Width::Given { value } => {
                    out.push(format!(
                        ".frame(width: {}{minimum})",
                        crate::expr::write(value)
                    ));
                }
            },
            _ => out.push(format!(".frame(maxWidth: {})", self.value(attribute))),
        }
        out
    }

    /// A height, written the same way a width is but on the other axis. A control's minimum is
    /// the width's to add, so it is not repeated here.
    fn height(&self, attribute: &Attribute) -> Vec<String> {
        match attribute.value.base() {
            Some(Value::Width { width }) => match width {
                Width::Fit => Vec::new(),
                Width::Fill => vec![".frame(maxHeight: .infinity)".to_owned()],
                Width::FillWhen { when } => vec![format!(
                    ".frame(maxHeight: {} ? .infinity : nil)",
                    crate::expr::write(when)
                )],
                Width::Max { limit } => {
                    vec![format!(".frame(maxHeight: {})", number(*limit))]
                }
                Width::GivenMax { value } => {
                    vec![format!(".frame(maxHeight: {})", crate::expr::write(value))]
                }
                Width::Fixed { value } => vec![format!(".frame(height: {})", number(*value))],
                Width::Given { value } => {
                    vec![format!(".frame(height: {})", crate::expr::write(value))]
                }
            },
            _ => vec![format!(".frame(maxHeight: {})", self.value(attribute))],
        }
    }

    /// One attribute's value, reading the width class when it differs by one.
    fn value(&self, attribute: &Attribute) -> String {
        if attribute.is_uniform() {
            return attribute
                .value
                .base()
                .map_or_else(|| "nil".to_owned(), |value| self.one(value));
        }
        responsive_pick(&attribute.value, |value| self.one(value))
    }

    /// One value, whatever kind it is.
    fn one(&self, value: &Value) -> String {
        match value {
            Value::Token { token }
            | Value::Expr {
                expr: Expr::Token { token, .. },
            } => self.token(token),
            Value::Expr { expr } => expr::write(expr),
            Value::Keyword { keyword } => format!(".{}", camel_from_kebab(keyword)),
            Value::Width { width } => match width {
                Width::Fit | Width::Fill | Width::FillWhen { .. } => ".infinity".to_owned(),
                Width::Max { limit } | Width::Fixed { value: limit } => number(*limit),
                Width::Given { value } | Width::GivenMax { value } => expr::write(value),
            },
        }
    }
}

impl View<'_> {
    /// A token, read as a function of the width class when its value varies by one.
    fn token(&self, token: &ir::TokenRef) -> String {
        let name = TokenNames::qualified(token);
        if emit::varies_by_width(self.tokens, token) {
            format!("{name}(weftWidth)")
        } else {
            name
        }
    }
}

/// A value that differs by width class, as a call on the class the view is reading.
fn responsive_pick(value: &Responsive<Value>, mut one: impl FnMut(&Value) -> String) -> String {
    let arguments: Vec<String> = value
        .entries()
        .map(|(class, value)| format!("{}: {}", class.as_str(), one(value)))
        .collect();
    format!("weftWidth.pick({})", arguments.join(", "))
}

/// The keypath a `ForEach` identifies items by.
fn key_path(key: &Expr, item: &str) -> String {
    match key {
        Expr::Ref { name, path, .. } if name == item && !path.is_empty() => {
            format!("\\.{}", path.join("."))
        }
        // A key that is the item itself asks the element to identify itself.
        _ => "\\.self".to_owned(),
    }
}

/// The closure a handler becomes.
fn action_body(action: &Action) -> String {
    match action {
        Action::Emit { event, args } => {
            let arguments: Vec<String> = args.iter().map(expr::write).collect();
            format!(
                "{{ {}({}) }}",
                emit::lower_camel(&format!("on{}", emit::upper_camel(event))),
                arguments.join(", ")
            )
        }
        Action::SetState { name, value } => {
            format!("{{ {name} = {} }}", expr::write(value))
        }
        Action::ToggleState { name } => format!("{{ {name}.toggle() }}"),
    }
}

/// The modifiers an element's accessibility asks for.
fn accessibility(a11y: &Accessibility, optionals: &[String]) -> Vec<String> {
    let mut out = Vec::new();
    if a11y.hidden {
        out.push(".accessibilityHidden(true)".to_owned());
    }
    if a11y.merge_children {
        out.push(".accessibilityElement(children: .combine)".to_owned());
    }
    // What a screen reader is told is text, so a value that may be absent falls back to nothing
    // rather than refusing to compile.
    if let Some(label) = &a11y.label {
        out.push(format!(".accessibilityLabel({})", spoken(label, optionals)));
    }
    if let Some(value) = &a11y.value {
        out.push(format!(".accessibilityValue({})", spoken(value, optionals)));
    }
    if let Some(hint) = &a11y.hint {
        out.push(format!(".accessibilityHint({})", spoken(hint, optionals)));
    }
    out
}

/// A value a screen reader is given, which is always text.
fn spoken(value: &Value, optionals: &[String]) -> String {
    match value {
        Value::Expr { expr } if ir::draws_optional(expr, optionals) => {
            format!("{} ?? \"\"", expr::write(expr))
        }
        other => value_text(other),
    }
}

/// A value where Swift wants text, such as an accessibility label.
fn value_text(value: &Value) -> String {
    match value {
        Value::Expr { expr } => expr::write(expr),
        Value::Keyword { keyword } => quoted(keyword),
        Value::Token { token } => TokenNames::qualified(token),
        Value::Width { .. } => quoted(""),
    }
}

/// A run of text, with interpolation, as one Swift string literal.
fn text_literal(parts: &[TextPart], optionals: &[String], texts: &[String]) -> String {
    // A phrase is already text, so wrapping it in an interpolation would say the same thing twice.
    if let [TextPart::Interpolation { expr }] = parts
        && ir::draws_plain_text(expr, texts)
    {
        // A value that may be absent draws as nothing rather than as "Optional(...)".
        if ir::draws_optional(expr, optionals) {
            return format!(r#"{} ?? """#, expr::write(expr));
        }
        return expr::write(expr);
    }
    let mut out = String::from("\"");
    for part in parts {
        match part {
            TextPart::Literal { text } => {
                for c in text.chars() {
                    match c {
                        '"' => out.push_str("\\\""),
                        '\\' => out.push_str("\\\\"),
                        '\n' => out.push_str("\\n"),
                        other => out.push(other),
                    }
                }
            }
            TextPart::Interpolation { expr } => {
                // A value that may be absent draws as nothing rather than as `Optional("x")`.
                if ir::draws_optional(expr, optionals) {
                    use std::fmt::Write as _;
                    let _ = write!(out, r#"\({} ?? "")"#, expr::write(expr));
                } else {
                    out.push_str(&expr::interpolated(expr));
                }
            }
        }
    }
    out.push('"');
    out
}

/// The keyword an attribute was given, without its leading dot.
/// A keyword-valued attribute, written as `SwiftUI` writes it: a leading dot, and a conditional
/// over two of them where the value is chosen rather than stated.
fn chosen(attribute: &Attribute) -> String {
    match attribute.value.base() {
        Some(Value::Expr { expr }) => expr::write(expr),
        Some(Value::Keyword { keyword }) => format!(".{}", camel_from_kebab(keyword)),
        _ => ".center".to_owned(),
    }
}

fn keyword_of(attribute: &Attribute) -> String {
    match attribute.value.base() {
        Some(Value::Keyword { keyword }) => camel_from_kebab(keyword),
        _ => "center".to_owned(),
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
