//! Writing a Weft view tree as a Vue template.
//!
//! Every primitive becomes a real element with a Weft class, and the classes are styled once in
//! a generated stylesheet rather than per component, so the markup stays readable and the
//! styling stays in one place.

use emit::{Writer, quoted};
use ir::{
    Accessibility, Action, Attribute, Element, Expr, Node, Primitive, TextPart, Value, Width,
};
use pass::Adapters;

use crate::expr;

/// Everything writing a template needs beyond the tree itself.
pub struct Template<'a> {
    /// What each component name becomes on the web.
    pub adapters: &'a Adapters,
    /// Every prop and derived value that may be absent, so text drawn from one falls back.
    pub optionals: &'a [String],
    /// Every name that already holds a length, so a size worked out from one is not given units
    /// it already carries.
    pub lengths: &'a [String],
    /// What this component is called, which its own root element carries as a class so a
    /// stylesheet or a test can address one shared component rather than a stack in general.
    pub name: &'a str,
    /// The target being written, which is the web unless a project has named its own.
    pub target: &'a ir::Target,
    /// What the project calls each primitive, where it draws with its own components rather than
    /// the framework's elements. Empty for the framework's own.
    pub words: &'a std::collections::BTreeMap<String, String>,
}

/// Which way this element lays its own children out.
fn within_of(element: &Element) -> Within {
    match element.kind.primitive() {
        Some(Primitive::VStack | Primitive::List | Primitive::Scroll) => Within::Column,
        Some(Primitive::HStack) => Within::Row,
        _ => Within::Nothing,
    }
}

/// Which way the stack around a child runs, which decides what filling means.
///
/// A child told to fill along its parent's own axis takes the room the others leave, which the
/// browser spells `flex`. Across that axis it fills the parent's whole measure, which is a plain
/// hundred per cent. Told to fill with nothing around it, it fills its box.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Within {
    /// Inside a column: filling downwards takes the leftover room.
    Column,
    /// Inside a row: filling across takes the leftover room.
    Row,
    /// Not inside a stack that lays its children out in a line.
    Nothing,
}

/// One attribute as it is written on an element.
struct Written {
    name: String,
    value: Option<String>,
}

impl Written {
    fn bound(name: impl Into<String>, value: impl Into<String>) -> Self {
        Self {
            name: format!(":{}", name.into()),
            value: Some(value.into()),
        }
    }

    fn plain(name: impl Into<String>, value: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            value: Some(value.into()),
        }
    }

    fn bare(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            value: None,
        }
    }

    fn text(&self) -> String {
        match &self.value {
            Some(value) => format!("{}=\"{}\"", self.name, value.replace('"', "&quot;")),
            None => self.name.clone(),
        }
    }
}

impl Template<'_> {
    /// Write one node.
    /// The component's own body, whose outermost element carries the component's name as a class
    /// so a stylesheet or a test can address this one component rather than a stack in general.
    pub fn root(&self, w: &mut Writer, node: &Node) {
        let own = Written::plain("class", format!("weft-{}", kebab(self.name)));
        match node {
            Node::Element { element } => self.element(w, element, &[own], Within::Nothing),
            Node::Conditional {
                branches, fallback, ..
            } => {
                for (i, branch) in branches.iter().enumerate() {
                    let directive = if i == 0 { "v-if" } else { "v-else-if" };
                    let attribute = Written::plain(directive, expr::write(&branch.condition));
                    self.branch(
                        w,
                        &branch.body,
                        &[
                            attribute,
                            Written::plain("class", format!("weft-{}", kebab(self.name))),
                        ],
                        Within::Nothing,
                    );
                }
                if let Some(fallback) = fallback {
                    self.branch(
                        w,
                        fallback,
                        &[
                            Written::bare("v-else"),
                            Written::plain("class", format!("weft-{}", kebab(self.name))),
                        ],
                        Within::Nothing,
                    );
                }
            }
            other => self.node(w, other, Within::Nothing),
        }
    }

    pub fn node(&self, w: &mut Writer, node: &Node, within: Within) {
        match node {
            Node::Element { element } => self.element(w, element, &[], within),
            Node::Text { parts, .. } => w.line(text_run(parts, self.optionals)),
            Node::Conditional {
                branches, fallback, ..
            } => {
                for (i, branch) in branches.iter().enumerate() {
                    let directive = if i == 0 { "v-if" } else { "v-else-if" };
                    let attribute = Written::plain(directive, expr::write(&branch.condition));
                    self.branch(w, &branch.body, &[attribute], within);
                }
                if let Some(fallback) = fallback {
                    self.branch(w, fallback, &[Written::bare("v-else")], within);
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
                    // A template counts a number from one, and Weft counts positions from
                    // nothing, so the position beside each number is what the item is bound to.
                    // Binding the number itself drew one pip too many and started at one.
                    (Some(index), Expr::Range { .. }) => format!("(_, {index})"),
                    (None, Expr::Range { .. }) => format!("(_, {item})"),
                    (Some(index), _) => format!("({item}, {index})"),
                    (None, _) => item.clone(),
                };
                let attributes = vec![
                    Written::plain("v-for", format!("{binding} in {}", expr::write(list))),
                    Written::bound("key", expr::write(key)),
                ];
                self.branch(w, body, &attributes, within);
            }
            Node::Adaptive {
                arms, by_window, ..
            } => {
                // One element per class, each shown only at the widths it covers, so the switch
                // is declarative and needs no script.
                let read = if *by_window {
                    "weftWindowWidth"
                } else {
                    "weftWidth"
                };
                // One element per written arm, shown at every class that inherits it, so a class
                // between two arms draws the smaller one rather than nothing.
                for (classes, body) in arms.groups() {
                    let test: Vec<String> = classes
                        .iter()
                        // The attribute is written in double quotes, so a class inside it is in
                        // single ones; double quotes there come out as an escape.
                        .map(|class| format!("{read} === {}", expr::single_quoted(class.as_str())))
                        .collect();
                    let attribute = Written::plain("v-if", test.join(" || "));
                    self.branch(w, body, &[attribute], within);
                }
            }
            Node::Fragment { children, .. } => {
                for child in children {
                    self.node(w, child, within);
                }
            }
        }
    }

    /// Write a node that carries a directive, wrapping it in a template tag when it is not an
    /// element of its own.
    fn branch(&self, w: &mut Writer, node: &Node, attributes: &[Written], within: Within) {
        if let Node::Element { element } = node {
            self.element(w, element, attributes, within);
            return;
        }
        let written: Vec<String> = attributes.iter().map(Written::text).collect();
        w.line(format!("<template {}>", written.join(" ")));
        w.indented(|w| self.node(w, node, within));
        w.line("</template>");
    }

    /// Write one element, its attributes and its children.
    fn element(&self, w: &mut Writer, element: &Element, extra: &[Written], within: Within) {
        // What is drawn over it, at the size it ended up. A browser says that with a box that
        // positions, and a layer inside it taken out of the flow so it cannot change that size.
        if let Some(over) = &element.overlay {
            let placed = Self::overlay_place(over.alignment.as_deref());
            // The box is the wrapper's: a width measured against the parent, a fill along a row
            // or a stated height belong to it, and the thing itself fills the wrapper. Left on
            // the thing, a share of the wrapper's own width was a share of nothing.
            let (styles, _) = self.styled(element, within);
            let boxed: Vec<String> = styles
                .into_iter()
                .filter(|style| {
                    [
                        "'width'",
                        "'height'",
                        "'flex'",
                        "'min-width'",
                        "'max-width'",
                        "'min-height'",
                        "'max-height'",
                    ]
                    .iter()
                    .any(|key| style.starts_with(key))
                })
                .collect();
            let mut inner = element.clone();
            if !boxed.is_empty() {
                let sized =
                    |a: &Attribute, axis: &str| a.name == axis || a.name == format!("{axis}-share");
                let had_width = element.attributes.iter().any(|a| sized(a, "width"));
                let had_height = element.attributes.iter().any(|a| sized(a, "height"));
                inner
                    .attributes
                    .retain(|a| !sized(a, "width") && !sized(a, "height"));
                if had_width {
                    inner.attributes.push(Attribute::uniform(
                        "width",
                        Value::Width { width: Width::Fill },
                        element.span,
                    ));
                }
                if had_height {
                    inner.attributes.push(Attribute::uniform(
                        "height",
                        Value::Width { width: Width::Fill },
                        element.span,
                    ));
                }
            }
            inner.overlay = None;
            if boxed.is_empty() {
                w.line("<div class=\"weft-over\" style=\"position: relative\">");
            } else {
                w.line(format!(
                    "<div class=\"weft-over\" :style=\"{{ 'position': 'relative', {} }}\">",
                    boxed.join(", ")
                ));
            }
            w.indented(|w| {
                self.bare(w, &inner, extra, Within::Nothing);
                w.line(format!("<div style=\"position: absolute; {placed}\">"));
                w.indented(|w| self.node(w, &over.body, Within::Nothing));
                w.line("</div>");
            });
            w.line("</div>");
            return;
        }
        self.bare(w, element, extra, within);
    }

    /// Where a layer sits inside what it covers, in the words a browser lays out with. The names
    /// differ by platform, so the translation lives here rather than in what an author writes.
    fn overlay_place(alignment: Option<&str>) -> String {
        match alignment.unwrap_or("center") {
            "leading" => {
                "inset-block: 0; inset-inline-start: 0; display: flex; align-items: center"
            }
            "trailing" => "inset-block: 0; inset-inline-end: 0; display: flex; align-items: center",
            "top" => "inset-inline: 0; top: 0; display: flex; justify-content: center",
            "bottom" => "inset-inline: 0; bottom: 0; display: flex; justify-content: center",
            "topLeading" | "top-leading" => "top: 0; inset-inline-start: 0",
            "topTrailing" | "top-trailing" => "top: 0; inset-inline-end: 0",
            "bottomLeading" | "bottom-leading" => "bottom: 0; inset-inline-start: 0",
            "bottomTrailing" | "bottom-trailing" => "bottom: 0; inset-inline-end: 0",
            _ => "inset: 0; display: flex; align-items: center; justify-content: center",
        }
        .to_owned()
    }

    /// The element with nothing drawn over it.
    /// A `<slot>` is a place, not a box: it takes no style of its own, so anything said about
    /// how the children sit is said by a box around it, standing where the slot stood.
    fn boxed_slot(&self, element: &Element, within: Within) -> Option<Element> {
        if element.kind.primitive() != Some(Primitive::Slot) {
            return None;
        }
        let (styles, _) = self.styled(element, within);
        if styles.is_empty() {
            return None;
        }
        let mut inner = element.clone();
        inner
            .attributes
            .retain(|a| a.name == "index" || a.name == "slot" || a.name == "name");
        let mut box_element = Element::new(element.kind.clone(), element.span);
        box_element.kind = ir::ElementKind::Primitive {
            primitive: Primitive::VStack,
        };
        // The slot keeps its own name; the box around it has none to say.
        box_element.attributes = element
            .attributes
            .iter()
            .filter(|a| a.name != "index" && a.name != "slot" && a.name != "name")
            .cloned()
            .collect();
        box_element.children = vec![Node::Element {
            element: Box::new(inner),
        }];
        Some(box_element)
    }

    fn bare(&self, w: &mut Writer, element: &Element, extra: &[Written], within: Within) {
        // The box stands where the slot stood, so a fill along the row it sits in is a weight,
        // as it is for every other child of that row.
        if let Some(boxed) = self.boxed_slot(element, within) {
            self.element(w, &boxed, extra, within);
            return;
        }
        let (tag, own) = self.open(element, within);
        // A directive reads first, as Vue's own style guide has it. An element can be handed a
        // class from outside and carry one of its own; HTML has one class attribute, so the two
        // are written as one list of words.
        let outer_class = extra
            .iter()
            .find(|a| a.name == "class")
            .and_then(|a| a.value.clone());
        let mut attributes: Vec<String> = extra
            .iter()
            .filter(|a| a.name != "class")
            .map(Written::text)
            .collect();
        for written in own {
            match (&outer_class, written.strip_prefix("class=\"")) {
                (Some(outer), Some(rest)) => {
                    let inner = rest.trim_end_matches('"');
                    attributes.push(format!("class=\"{outer} {inner}\""));
                }
                _ => attributes.push(written),
            }
        }
        if let Some(outer) = &outer_class
            && !attributes.iter().any(|a| a.starts_with("class=\""))
        {
            // A component has no class of its own, so this one reads first, as it does on an
            // element that has.
            attributes.insert(0, format!("class=\"{outer}\""));
        }

        let inline = element.kind.primitive() == Some(Primitive::Text);
        let children: Vec<&Node> = element
            .children
            .iter()
            .filter(|child| !(inline && matches!(child, Node::Text { .. })))
            .collect();
        let content = if inline {
            element
                .children
                .iter()
                .find_map(|child| match child {
                    Node::Text { parts, .. } => Some(text_run(parts, self.optionals)),
                    _ => None,
                })
                .unwrap_or_default()
        } else {
            String::new()
        };

        let head = if attributes.is_empty() {
            format!("<{tag}")
        } else {
            format!("<{tag} {}", attributes.join(" "))
        };

        // The waiting mark carries its own arc: three quarters of a ring, two points wide with
        // round ends, on the same geometry every target draws.
        if element.kind.primitive() == Some(Primitive::Progress) {
            open_tag(w, &tag, &attributes, ">");
            w.indented(|w| w.line(PROGRESS_ARC));
            w.line(format!("</{tag}>"));
            return;
        }
        if children.is_empty() && content.is_empty() {
            open_tag(w, &tag, &attributes, " />");
            return;
        }
        if children.is_empty() && !content.is_empty() {
            let one_line = format!("{head}>{content}</{tag}>");
            if one_line.chars().count() + w.depth() * 2 <= 100 {
                w.line(one_line);
            } else {
                open_tag(w, &tag, &attributes, ">");
                w.indented(|w| w.line(content));
                w.line(format!("</{tag}>"));
            }
            return;
        }

        open_tag(w, &tag, &attributes, ">");
        w.indented(|w| {
            if !content.is_empty() {
                w.line(content);
            }
            // What the children are laid out along, so one of them told to fill knows whether
            // that means the room the others leave or the whole measure across.
            let inside = within_of(element);
            for child in children {
                self.node(w, child, inside);
            }
        });
        w.line(format!("</{tag}>"));
    }

    /// The tag an element becomes, and every attribute written on it.
    fn open(&self, element: &Element, within: Within) -> (String, Vec<String>) {
        let mut attributes: Vec<Written> = Vec::new();
        let tag = if let Some(primitive) = element.kind.primitive() {
            // A slot is where children land, not an element of its own, so it carries nothing: a
            // class or a style on it would be dropped by the compiler anyway.
            if primitive != Primitive::Slot {
                let mut class = class_of(primitive);
                // A scroll that goes across overflows the other way, which is a class of its own.
                if primitive == Primitive::Scroll
                    && element
                        .attribute("axis")
                        .is_some_and(|axis| format!("{axis:?}").contains("horizontal"))
                {
                    class.push_str(" weft-scroll-across");
                }
                // A scroll that opens on its newest line and follows it.
                if primitive == Primitive::Scroll && element.attribute("anchor").is_some() {
                    class.push_str(" weft-scroll-newest");
                }
                attributes.push(Written::plain("class", class));
            }
            // A slot the caller fills once per item names that item, which is how Vue hands a
            // value to the template filling it.
            if primitive == Primitive::Slot
                && let Some(index) = element.attribute("index")
            {
                attributes.push(Written::bound("index", self.value(index)));
            }
            // A named slot is a named slot in Vue too, which is what the whole idea is borrowed
            // from: `<template #mark>` fills it at the call site.
            if primitive == Primitive::Slot
                && let Some(name) = element.slot_name()
            {
                attributes.push(Written::plain("name", name));
            }
            if primitive == Primitive::Progress {
                attributes.push(Written::plain("viewBox", "0 0 24 24"));
                attributes.push(Written::plain("role", "progressbar"));
            }
            if primitive == Primitive::Button {
                attributes.push(Written::plain("type", "button"));
                match (element.handler("tap"), element.handler("double-tap")) {
                    // Two taps are told apart by a beat: the single waits it out, the second
                    // tap inside it is the double.
                    (once, Some(twice)) => attributes.push(Written::plain(
                        "@click",
                        format!(
                            "weftTaps($event, () => {}, () => {})",
                            once.map_or_else(
                                || "{}".to_owned(),
                                |handler| action_body(&handler.action)
                            ),
                            action_body(&twice.action)
                        ),
                    )),
                    (Some(handler), None) => {
                        attributes.push(Written::plain("@click", action_body(&handler.action)));
                    }
                    (None, None) => {}
                }
            }
            self.tag_of(primitive)
        } else {
            let name = element.kind.name();
            let symbol = self
                .adapters
                .get(name)
                .and_then(|adapter| adapter.symbol(self.target))
                .unwrap_or(name);
            // A path names the file; the tag is the component at the end of it.
            symbol
                .rsplit('/')
                .next()
                .unwrap_or(symbol)
                .trim_end_matches(".vue")
                .to_owned()
        };

        let (style, more) = self.styled(element, within);
        attributes.extend(more);
        if !style.is_empty() {
            attributes.push(Written::bound(
                "style",
                format!("{{ {} }}", style.join(", ")),
            ));
        }
        // A component declares its events, so a handler on one is listened for by name. A
        // primitive's tap is already on the element itself.
        if element.kind.primitive().is_none() {
            for handler in &element.handlers {
                attributes.push(Written::plain(
                    format!("@{}", handler.event),
                    action_body(&handler.action),
                ));
            }
        }
        let interactive = element
            .kind
            .primitive()
            .is_some_and(Primitive::is_interactive);
        let optionals = self.optionals;
        attributes.extend(aria(&element.a11y, interactive, &|value| match value {
            // What a screen reader is told is text, so a value that may be absent falls back.
            Value::Expr { expr } if ir::draws_optional(expr, optionals) => {
                format!("{} ?? ''", expr::write(expr))
            }
            other => Self::text_value(other),
        }));

        (tag, attributes.iter().map(Written::text).collect())
    }

    /// One value where what reads it takes a value left off but not a null: the browser's own
    /// attributes, and an adapter a client wrote.
    ///
    /// A component's optional prop takes either word for absent, because an api says null and a
    /// caller who leaves a prop off says undefined. Where a value crosses into something that
    /// knows only one of them, it is said that way.
    fn absent_as_undefined(&self, attribute: &Attribute) -> String {
        let written = self.value(attribute);
        let optional = attribute
            .value
            .base()
            .and_then(|held| match held {
                Value::Expr { expr } => Some(expr),
                _ => None,
            })
            .is_some_and(|expr| ir::draws_optional(expr, self.optionals));
        if optional {
            return format!("{written} ?? undefined");
        }
        written
    }

    /// Every style entry an element's attributes ask for, and the plain attributes among them.
    /// One property whose value is a measurement, named after itself.
    ///
    /// How solid a thing is, is a fraction of one rather than a length: a literal written as
    /// `0.8px` is a value the browser throws away, and the thing stayed solid wherever a
    /// component named a number instead of a prop.
    fn measured(&self, attribute: &Attribute) -> String {
        let written = if attribute.name == "opacity" {
            self.value(attribute)
        } else {
            self.length(attribute)
        };
        format!("'{}': {written}", css_property(&attribute.name))
    }

    /// One property of how text is set, named after itself.
    fn typeset(&self, attribute: &Attribute) -> String {
        match attribute.name.as_str() {
            "weight" => format!("'font-weight': {}", css_weight(attribute)),
            "columns" => format!("'--weft-columns': {}", self.value(attribute)),
            "line-spacing" | "tracking" => self.spaced(attribute),
            // A style at a size the component works out. A CSS variable cannot be taken apart in
            // the page, so the token is set whole and the size written after it: the shorthand
            // resets the size, and the property after it sets the one that was asked for.
            _ => match attribute.value.base() {
                Some(Value::Expr {
                    expr:
                        Expr::Call {
                            builtin,
                            receiver,
                            args,
                            ..
                        },
                }) if *builtin == ir::Builtin::At => {
                    let size = args
                        .first()
                        .map(|size| self.given(size))
                        .unwrap_or_default();
                    format!("'font': {}, 'font-size': {size}", expr::write(receiver))
                }
                _ => format!("'font': {}", self.value(attribute)),
            },
        }
    }

    /// A turn and a nudge as one transform, which is how the browser takes both.
    fn transformed(&self, element: &Element) -> String {
        let mut pieces: Vec<Piece> = Vec::new();
        if element.attribute("nudge-x").is_some() || element.attribute("nudge-y").is_some() {
            pieces.push(Piece::Fixed("translate(".to_owned()));
            pieces.push(self.length_piece(element, "nudge-x"));
            pieces.push(Piece::Fixed("px, ".to_owned()));
            pieces.push(self.length_piece(element, "nudge-y"));
            pieces.push(Piece::Fixed("px)".to_owned()));
        }
        if element.attribute("rotation").is_some() {
            if !pieces.is_empty() {
                pieces.push(Piece::Fixed(" ".to_owned()));
            }
            pieces.push(Piece::Fixed("rotate(".to_owned()));
            pieces.push(self.length_piece(element, "rotation"));
            pieces.push(Piece::Fixed("deg)".to_owned()));
        }
        // Drawn bigger or smaller than the room it was given, which is a transform like the rest.
        if element.attribute("scale").is_some() {
            if !pieces.is_empty() {
                pieces.push(Piece::Fixed(" ".to_owned()));
            }
            pieces.push(Piece::Fixed("scale(".to_owned()));
            pieces.push(self.length_piece(element, "scale"));
            pieces.push(Piece::Fixed(")".to_owned()));
        }
        Self::joined("transform", &pieces)
    }

    /// The depth under something, as the one property the browser takes it as.
    fn shadowed(&self, element: &Element, colour: &Attribute) -> String {
        // How far it is cast, said the same here as everywhere: every shadow in a design falls
        // downward, and left unsaid it sat evenly around the thing.
        let pieces = vec![
            Piece::Fixed("0 ".to_owned()),
            self.length_piece(element, "shadow-cast"),
            Piece::Fixed("px ".to_owned()),
            self.length_piece(element, "shadow-radius"),
            Piece::Fixed("px ".to_owned()),
            Piece::written(self.value(colour)),
        ];
        Self::joined("box-shadow", &pieces)
    }

    /// One part of a built property: the value where the element carries it, and zero where not.
    fn length_piece(&self, element: &Element, name: &str) -> Piece {
        element.attribute(name).map_or_else(
            || Piece::Fixed("0".to_owned()),
            |found| Piece::written(self.value(found)),
        )
    }

    /// One property built from several parts, as a plain string where every part is fixed.
    ///
    /// A template around values that never change is work the browser repeats on every render for
    /// one answer, so it is only written where something in it actually changes.
    fn joined(property: &str, pieces: &[Piece]) -> String {
        if pieces.iter().all(Piece::is_fixed) {
            let built: String = pieces.iter().map(Piece::plain).collect();
            return format!("'{property}': '{built}'");
        }
        let built: String = pieces
            .iter()
            .map(|piece| match piece {
                Piece::Fixed(text) => text.clone(),
                Piece::Changing(written) => format!("${{{written}}}"),
            })
            .collect();
        format!("'{property}': `{built}`")
    }

    /// A hairline as one CSS property: one plain string where both the width and the colour are
    /// fixed, and a template only where something in it actually changes.
    fn bordered(&self, element: &Element, attribute: &Attribute) -> String {
        let width = element
            .attribute("border-width")
            .map_or_else(|| "1".to_owned(), |found| self.value(found));
        let colour = self.value(attribute);
        // An edge drawn in dashes says the shape of something that is not there yet. CSS takes
        // the dash as a style rather than a length, so how long each dash is rides a second
        // property the browser reads off the same edge.
        let kind = if element.attribute("border-dash").is_some() {
            "dashed"
        } else {
            "solid"
        };
        if width.chars().all(|c| c.is_ascii_digit())
            && colour.starts_with('\'')
            && colour.ends_with('\'')
        {
            format!("'border': '{width}px {kind} {}'", colour.trim_matches('\''))
        } else {
            format!("'border': `${{{width}}}px {kind} ${{{colour}}}`")
        }
    }

    /// There and not to be acted on.
    ///
    /// On a button the attribute is the whole of it; on anything else the browser has no such idea,
    /// so the pointer is taken away and assistive technology is told, which is what it means.
    /// Rounded at one end only. One CSS property names one corner, so the pair is said as the
    /// shorthand, which takes all four and leaves the other two square.
    fn one_end(&self, said: &str, attribute: &Attribute) -> String {
        let held = self.value(attribute);
        if said == "radius-top" {
            format!("'border-radius': `${{{held}}} ${{{held}}} 0 0`")
        } else {
            format!("'border-radius': `0 0 ${{{held}}} ${{{held}}}`")
        }
    }

    fn unreachable(
        &self,
        attribute: &Attribute,
        style: &mut Vec<String>,
        attributes: &mut Vec<Written>,
    ) {
        let said = self.value(attribute);
        attributes.push(Written::bound("disabled", said.clone()));
        attributes.push(Written::bound("aria-disabled", said.clone()));
        style.push(format!("'pointer-events': {said} ? 'none' : 'auto'"));
    }

    /// How many lines a paragraph may run to, which the stylesheet reads off this.
    fn line_limit(&self, attribute: &Attribute) -> String {
        format!("'--weft-line-limit': {}", self.value(attribute))
    }

    /// Digits held to one width, so a count or a clock does not shift as it changes.
    const LINED_DIGITS: &'static str = "'font-variant-numeric': 'tabular-nums'";

    /// One property written once, keeping the first of any said twice.
    ///
    /// A column says where its children sit, and a fill across it says the same thing again:
    /// written twice, the object literal held the same key twice and the browser took whichever
    /// it read last. What the element itself says comes first, so that is the one kept.
    fn said_once(style: Vec<String>) -> Vec<String> {
        let mut said: Vec<String> = Vec::new();
        style
            .into_iter()
            .filter(|entry| {
                let property = entry.split(':').next().unwrap_or(entry).trim().to_owned();
                let first = !said.contains(&property);
                if first {
                    said.push(property);
                }
                first
            })
            .collect()
    }

    /// Where a filled element's content sits, said on the axis the element runs along: a row says
    /// it along its main axis, a column across it.
    fn placement(&self, element: &Element, attribute: &Attribute) -> String {
        let named = self.value(attribute);
        let held = Self::placed(named.trim_matches('\'').trim_start_matches('.'));
        let along = matches!(element.kind.primitive(), Some(ir::Primitive::HStack));
        let property = if along {
            "justify-content"
        } else {
            "align-items"
        };
        format!("'{property}': '{held}'")
    }

    /// Where a filled element's content sits, in the words a browser lays out with.
    fn placed(named: &str) -> &'static str {
        match named {
            "leading" | "topLeading" | "bottomLeading" | "top" => "flex-start",
            "trailing" | "topTrailing" | "bottomTrailing" | "bottom" => "flex-end",
            _ => "center",
        }
    }

    /// A picture's source. A literal one is a plain attribute; binding it would be a detour through
    /// the expression compiler for a value that never changes. One whose address may be absent is
    /// bound through one word for absent rather than two: the browser's own attribute takes a
    /// value left off, and a value an api gave as null is the same absence said the other way.
    fn source(&self, attribute: &Attribute) -> Written {
        match Self::literal_text(attribute) {
            Some(text) => Written::plain("src", text),
            None => Written::bound("src", self.absent_as_undefined(attribute)),
        }
    }

    /// How a picture sits in its box: what Weft calls filling the browser calls covering, and
    /// fitting inside it containing.
    fn fit_style(&self, attribute: &Attribute) -> String {
        let value = match Self::literal_text(attribute).as_deref() {
            Some("fill") => "'cover'".to_owned(),
            Some("fit") => "'contain'".to_owned(),
            _ => self.value(attribute),
        };
        format!("'object-fit': {value}")
    }

    /// A share of the parent. Along the stack it sits in it is a flex weight, so two halves beside
    /// a gap still fit the row; across the other axis it is the percentage it says.
    fn share_style(&self, attribute: &Attribute, axis: &str, along: bool) -> Vec<String> {
        if along {
            vec![
                format!("'flex': `${{{}}} 1 0%`", self.value(attribute)),
                format!("'min-{axis}': '0'"),
                "'transition': 'flex-grow 0.5s ease-out'".to_owned(),
            ]
        } else {
            vec![format!("'{axis}': `${{{} * 100}}%`", self.value(attribute))]
        }
    }

    fn styled(&self, element: &Element, within: Within) -> (Vec<String>, Vec<Written>) {
        let mut attributes: Vec<Written> = Vec::new();
        let is_primitive = element.kind.primitive().is_some();
        // A stack aligns its children across the cross axis; a paragraph aligns its own lines.
        let is_text = element.kind.primitive() == Some(Primitive::Text);
        let mut style: Vec<String> = Vec::new();
        // One transform carries a turn and a nudge together, so it is written once.
        let mut said_transform = false;
        // A slot's name is the slot's own, written where the element is opened; nothing further
        // is said about it here.
        let is_slot = element.kind.primitive() == Some(Primitive::Slot);
        // Space said after a size is space around it, which is what the other two targets draw:
        // a box framed and then padded is the frame plus the padding. A browser takes a padding
        // out of a stated size instead unless it is told the size is the content's, so a pull's
        // three dots came out half as tall here as on a phone.
        if padding_outside(element) {
            style.push("'box-sizing': 'content-box'".to_owned());
        }
        for attribute in element
            .attributes
            .iter()
            .filter(|attribute| !(is_slot && attribute.name == "name"))
        {
            match (is_primitive, attribute.name.as_str()) {
                // Nothing of their own: a slot is the arm's, a width rides with its colour, and
                // which way a scroll goes is already the class it carries.
                (
                    _,
                    "slot" | "key" | "index" | "border-width" | "border-dash" | "motion-value"
                    // A curve rides with the motion it belongs to, said once in the transition.
                    | "curve" | "shadow-radius" | "shadow-cast",
                )
                | (true, "axis" | "anchor") => {}

                // Where a thing sits and how solid it is are Weft's own words about the box
                // around it, said in the style whatever carries them. A corner, a ground and a
                // colour are deliberately not: an adapter may own any of them, and a component
                // that declares one would have it taken off it.
                // A rule is its own top border, so the colour it is given is that border's
                // rather than the text colour nothing inside it would read.
                (true, "foreground" | "color")
                    if element.kind.primitive() == Some(Primitive::Divider) =>
                {
                    style.push(format!("'border-top-color': {}", self.length(attribute)));
                }
                (
                    _,
                    "padding" | "opacity" | "padding-top" | "padding-bottom" | "padding-leading"
                    | "padding-trailing" | "padding-x" | "padding-y",
                )
                | (
                    true,
                    "spacing" | "background" | "foreground" | "color" | "radius" | "corner-radius",
                ) => style.push(self.measured(attribute)),
                // One word heavier than its line, the typography token that carries a whole style,
                // the columns a grid's own rule reads, and how far apart a paragraph's lines and
                // letters sit. Each is one property named after itself.
                (
                    true,
                    "weight" | "type" | "text-style" | "columns" | "line-spacing" | "tracking",
                ) => {
                    style.push(self.typeset(attribute));
                }
                // What moves when something changes: the browser moves every drawn property of
                // its own accord once it is told how long to take. The value the motion follows
                // is the natives' to key on; here the change itself is what the browser sees.
                (_, "motion") => style.push(self.moving(attribute, element)),
                (true, "line-limit") => style.push(self.line_limit(attribute)),
                (_, "digits") => style.push(Self::LINED_DIGITS.to_owned()),
                // How big anything draws is the layout around it, and for a component Vue hands
                // the style straight to its own root element.
                (_, "width") => style.extend(self.width_style(attribute, within)),
                (_, "height") => style.extend(self.height_style(attribute, within)),
                (_, "aspect") => {
                    style.push(format!("'aspect-ratio': {}", self.value(attribute)));
                }
                // A share of the parent is a percentage, which is what a browser lays out with.
                // Where an author says where the filled content sits, a browser places it on the
                // axis the element runs along: a row along its main axis, a column across it.
                (_, "frame-align") => style.push(self.placement(element, attribute)),
                (_, "width-share") => {
                    style.extend(self.share_style(attribute, "width", within == Within::Row));
                }
                (_, "height-share") => {
                    style.extend(self.share_style(attribute, "height", within == Within::Column));
                }
                (_, "visible") => {
                    attributes.push(Written::plain("v-show", self.value(attribute)));
                }
                // A control that is there but cannot be acted on. On a button the attribute is the
                // whole of it; on anything else the browser has no such idea, so the pointer is
                // taken away and assistive technology is told, which is what the attribute means.
                (_, "disabled") => self.unreachable(attribute, &mut style, &mut attributes),
                (_, said @ ("radius-top" | "radius-bottom")) => {
                    style.push(self.one_end(said, attribute));
                }
                // A hairline, in the colour it is given; the width rides with it.
                (true, "border") => style.push(self.bordered(element, attribute)),
                // Turned, scaled and nudged from where the layout put it: one transform carries
                // all three, so whichever is written first says the whole of it and the rest say
                // nothing.
                (_, "rotation" | "scale" | "nudge-x" | "nudge-y") => {
                    if !said_transform {
                        said_transform = true;
                        style.push(self.transformed(element));
                    }
                }
                // The depth under something, which rides with how far it spreads and falls.
                (_, "shadow") => style.push(self.shadowed(element, attribute)),

                (true, "align") if is_text => {
                    let value = match Self::literal_text(attribute).as_deref() {
                        Some("leading") => "'left'".to_owned(),
                        Some("trailing") => "'right'".to_owned(),
                        Some("center") => "'center'".to_owned(),
                        _ => self.value(attribute),
                    };
                    style.push(format!("'text-align': {value}"));
                }
                (true, "align") => style.extend(self.alignment(attribute)),
                (true, "url" | "name") => attributes.push(self.source(attribute)),
                (true, "fit") => style.push(self.fit_style(attribute)),
                (true, other) => {
                    attributes.push(Written::bound(other, self.value(attribute)));
                }
                (false, other) => match attribute.value.base() {
                    // A name from a fixed set reads better as a plain attribute than as a bound
                    // string, and Vue passes it through unchanged either way.
                    Some(Value::Keyword { keyword }) if attribute.is_uniform() => {
                        attributes.push(Written::plain(other, keyword.clone()));
                    }
                    _ => attributes.push(Written::bound(other, self.value(attribute))),
                },
            }
        }
        self.fill_upward(element, within, &mut style);
        (Self::said_once(style), attributes)
    }

    /// Whether a row or column was given a measure along its own axis and no word on where its
    /// content sits: it then centres its children in that measure, as the dialect's stack does.
    fn measured_along(element: &Element) -> bool {
        let name = match element.kind.primitive() {
            Some(Primitive::HStack) => "width",
            Some(Primitive::VStack) => "height",
            _ => return false,
        };
        element.attribute("frame-align").is_none()
            && element.attribute(name).is_some_and(|attribute| {
                !matches!(
                    attribute.value.base(),
                    Some(Value::Width { width: Width::Fit })
                )
            })
    }

    /// The last words on a box: a sized text is centred, and a fill reaches up through what
    /// holds it. A button is the box a row lays out, not the label inside it, and a stack that
    /// holds something filling is as wide as the room it is given, as it is on every other
    /// platform; without this three even words in a strip sat bunched at its centre, each `100%`
    /// of a row that was only as wide as its words. What a slot brings is not known here, so a
    /// stack holding one fills across where it is layered, which is where it had nothing to
    /// take its width from; laid along a row or down a column it stays the size of what it is
    /// handed, and the column centres it, as a button holding one does too.
    fn fill_upward(&self, element: &Element, within: Within, style: &mut Vec<String>) {
        Self::centre_sized_text(element, style);
        if Self::measured_along(element) {
            style.push("'justify-content': 'center'".to_owned());
        }
        let holder = matches!(
            element.kind.primitive(),
            Some(Primitive::Button | Primitive::HStack | Primitive::VStack | Primitive::ZStack)
        );
        if !holder || element.attribute("width").is_some() {
            return;
        }
        let mut slotted = false;
        let filling = element.children.iter().find_map(|child| match child {
            Node::Element { element: inner } => {
                slotted |= inner.kind.primitive() == Some(Primitive::Slot);
                inner.attribute("width").filter(|width| {
                    matches!(
                        width.value.base(),
                        Some(Value::Width {
                            width: Width::Fill | Width::FillWhen { .. }
                        })
                    )
                })
            }
            _ => None,
        });
        // A spacer is greedy on every other platform: a row holding one takes all the width it
        // is offered and a column holding one all the height, which is how a head with a title,
        // a spacer and a close puts the close at the far edge. The browser's flex item hugs
        // unless told, so the stack is told here, along its own axis, when nothing else sized it.
        let spacer = element.children.iter().any(|child| {
            matches!(child, Node::Element { element: inner } if inner.kind.primitive() == Some(Primitive::Spacer))
        });
        if let Some(width) = filling {
            style.extend(self.width_style(width, within));
        } else if spacer && element.kind.primitive() == Some(Primitive::HStack) {
            style.extend(match within {
                Within::Row => vec!["'flex': '1 1 0%'".to_owned(), "'min-width': '0'".to_owned()],
                Within::Column | Within::Nothing => vec!["'width': '100%'".to_owned()],
            });
        } else if slotted
            && within == Within::Nothing
            && element.kind.primitive() != Some(Primitive::Button)
        {
            style.push("'width': '100%'".to_owned());
        }
        if spacer
            && element.kind.primitive() == Some(Primitive::VStack)
            && element.attribute("height").is_none()
        {
            style.extend(match within {
                Within::Column => vec![
                    "'flex': '1 1 0%'".to_owned(),
                    "'min-height': '0'".to_owned(),
                ],
                Within::Row | Within::Nothing => vec!["'height': '100%'".to_owned()],
            });
        }
    }

    /// A frame centres what it holds on the reference, and a browser starts a text at the top
    /// left of its box: held to a stated width its lines centre, and held to a stated height it
    /// sits halfway down.
    fn centre_sized_text(element: &Element, style: &mut Vec<String>) {
        if element.kind.primitive() != Some(Primitive::Text) {
            return;
        }
        // Held to a width, stated or the whole of its row: across a row a filled width is a flex
        // share rather than a width, and the text centres in that share the same.
        let held = element.attribute("width").is_some_and(|attribute| {
            matches!(
                attribute.value.base(),
                Some(Value::Width {
                    width: Width::Fixed { .. } | Width::Given { .. } | Width::Fill
                })
            )
        });
        if (held || style.iter().any(|entry| entry.starts_with("'width': '")))
            && element.attribute("align").is_none()
        {
            style.push("'text-align': 'center'".to_owned());
        }
        if style.iter().any(|entry| entry.starts_with("'height': '")) {
            style.push("'align-content': 'center'".to_owned());
        }
    }

    /// Where a stack puts its children. The cross axis is the one it does not run along, so the same
    /// word means the near edge on either: a column leads at the left, a row at the top. A box
    /// aligns on both axes at once, which is two properties.
    fn alignment(&self, attribute: &Attribute) -> Vec<String> {
        let word =
            Self::literal_text(attribute).map(|text| text.to_lowercase().replace(['-', '_'], ""));
        let (cross, main) = match word.as_deref() {
            Some("leading" | "top") => ("'flex-start'".to_owned(), None),
            Some("trailing" | "bottom") => ("'flex-end'".to_owned(), None),
            Some("center") => ("'center'".to_owned(), None),
            Some("topleading") => ("'flex-start'".to_owned(), Some("'flex-start'")),
            Some("toptrailing") => ("'flex-end'".to_owned(), Some("'flex-start'")),
            Some("bottomleading") => ("'flex-start'".to_owned(), Some("'flex-end'")),
            Some("bottomtrailing") => ("'flex-end'".to_owned(), Some("'flex-end'")),
            _ => (self.value(attribute), None),
        };
        let mut out = vec![format!("'align-items': {cross}")];
        if let Some(main) = main {
            out.push(format!("'justify-content': {main}"));
        }
        out
    }

    /// The style entries a height asks for.
    fn height_style(&self, attribute: &Attribute, within: Within) -> Vec<String> {
        match attribute.value.base() {
            Some(Value::Width { width }) => match width {
                Width::Fit => Vec::new(),
                // Down a column, filling is the room the others leave, which is what `flex` says
                // and what `height` cannot: a hundred per cent of a column is its whole measure,
                // and two of those overflow it. Across a row it is the whole measure, as written.
                Width::Fill => match within {
                    Within::Column => vec![
                        "'flex': '1 1 0%'".to_owned(),
                        "'min-height': '0'".to_owned(),
                    ],
                    Within::Row | Within::Nothing => vec!["'height': '100%'".to_owned()],
                },
                // The browser takes the condition in the value itself: a height of nothing is the
                // height of what is inside it, which is what every other platform calls fitting.
                Width::FillWhen { when } => match within {
                    Within::Column => vec![
                        format!("'flex': {} ? '1 1 0%' : '0 1 auto'", expr::write(when)),
                        "'min-height': '0'".to_owned(),
                    ],
                    Within::Row | Within::Nothing => {
                        vec![format!("'height': {} ? '100%' : 'auto'", expr::write(when))]
                    }
                },
                Width::Max { limit } => {
                    vec![format!("'max-height': '{}px'", emit::number(*limit))]
                }
                // A stated height is that height; down a column a flex item gives it up unless it
                // is told not to.
                Width::Fixed { value } => {
                    let mut out = vec![format!("'height': '{}px'", emit::number(*value))];
                    if within == Within::Column {
                        out.push("'flex': 'none'".to_owned());
                    }
                    out
                }
                // Worked out as the page draws, so the pixels are joined on at that point.
                Width::Given { value } => {
                    let mut out = vec![format!("'height': {}", self.given(value))];
                    if within == Within::Column {
                        out.push("'flex': 'none'".to_owned());
                    }
                    out
                }
                Width::GivenMax { value } => {
                    vec![format!("'max-height': {}", self.given(value))]
                }
            },
            _ => Vec::new(),
        }
    }

    /// The width, in the CSS a browser lays out with.
    fn width_style(&self, attribute: &Attribute, within: Within) -> Vec<String> {
        match attribute.value.base() {
            Some(Value::Width { width }) => match width {
                Width::Fit => Vec::new(),
                // Along a row, filling is the room the others leave; down a column it is the
                // whole measure across.
                Width::Fill => match within {
                    Within::Row => {
                        vec!["'flex': '1 1 0%'".to_owned(), "'min-width': '0'".to_owned()]
                    }
                    Within::Column | Within::Nothing => vec!["'width': '100%'".to_owned()],
                },
                Width::FillWhen { when } => match within {
                    Within::Row => vec![
                        format!("'flex': {} ? '1 1 0%' : '0 1 auto'", expr::write(when)),
                        "'min-width': '0'".to_owned(),
                    ],
                    Within::Column | Within::Nothing => {
                        vec![format!("'width': {} ? '100%' : 'auto'", expr::write(when))]
                    }
                },
                Width::Max { limit } => {
                    vec![
                        "'width': '100%'".to_owned(),
                        format!("'max-width': '{}px'", emit::number(*limit)),
                    ]
                }
                Width::GivenMax { value } => {
                    vec![
                        "'width': '100%'".to_owned(),
                        format!("'max-width': {}", self.given(value)),
                    ]
                }
                // A stated width is that width. Along a row a flex item shrinks below what it was
                // given unless it is told not to, which is how a three-point rule beside a
                // paragraph came out as nothing at all.
                Width::Fixed { value } => {
                    let mut out = vec![format!("'width': '{}px'", emit::number(*value))];
                    if within == Within::Row {
                        out.push("'flex': 'none'".to_owned());
                    }
                    out
                }
                Width::Given { value } => {
                    let mut out = vec![format!("'width': {}", self.given(value))];
                    if within == Within::Row {
                        out.push("'flex': 'none'".to_owned());
                    }
                    out
                }
            },
            _ => Vec::new(),
        }
    }

    /// One attribute's value, reading the width class when it differs by one.
    fn value(&self, attribute: &Attribute) -> String {
        if attribute.is_uniform() {
            return attribute
                .value
                .base()
                .map_or_else(|| "undefined".to_owned(), |held| self.one(held));
        }
        let arms: Vec<String> = attribute
            .value
            .entries()
            .map(|(class, value)| format!("{}: {}", class.as_str(), self.one(value)))
            .collect();
        format!("weftPick({{ {} }}, weftWidth)", arms.join(", "))
    }

    /// How long a change takes, as the transition every drawn property of the element follows.
    ///
    /// A token names one length, and the transition is then one string. A length that depends on
    /// something — whether the person asked for less movement, most of all — is worked out as the
    /// page draws, so the string is built around it rather than written whole.
    fn moving(&self, attribute: &Attribute, element: &Element) -> String {
        let held = self.length(attribute);
        // A curve a design names is the one the change follows; without one a change eases in and
        // out, as it does on every target.
        let eased = element
            .attribute("curve")
            .map_or_else(|| "'ease-in-out'".to_owned(), |curve| self.length(curve));
        if held.starts_with('\'') && held.ends_with('\'') && !held[1..held.len() - 1].contains('\'')
        {
            if let Some(word) = eased.strip_prefix('\'').and_then(|w| w.strip_suffix('\'')) {
                return format!("'transition': 'all {} {word}'", held.trim_matches('\''));
            }
            return format!(
                "'transition': `all {} ${{{eased}}}`",
                held.trim_matches('\'')
            );
        }
        format!("'transition': `all ${{{held}}} ${{{eased}}}`")
    }

    /// How far apart a paragraph's lines sit, or its letters, as the one CSS property each is.
    fn spaced(&self, attribute: &Attribute) -> String {
        let property = if attribute.name == "tracking" {
            "letter-spacing"
        } else {
            "line-height"
        };
        format!("'{property}': {}", self.length(attribute))
    }

    /// A size worked out as the page draws, written as the CSS a browser lays out with.
    ///
    /// A design token is already a length with its own units on it; a number worked out from
    /// anything else is a count of pixels and has to say so.
    fn given(&self, value: &ir::Expr) -> String {
        // A length that may be nothing: the arm that is nothing stays nothing, so the browser
        // drops the property, and only the arm that is a length wears its units.
        if let ir::Expr::Conditional {
            condition,
            then,
            otherwise,
            ..
        } = value
            && (matches!(**then, ir::Expr::Nothing { .. })
                || matches!(**otherwise, ir::Expr::Nothing { .. }))
        {
            let arm = |e: &ir::Expr| {
                if matches!(e, ir::Expr::Nothing { .. }) {
                    "undefined".to_owned()
                } else {
                    self.given(e)
                }
            };
            return format!(
                "{} ? {} : {}",
                expr::write(condition),
                arm(then),
                arm(otherwise)
            );
        }
        let written = expr::write(value);
        if self.holds_a_length(value) {
            return written;
        }
        // A length on this target is a custom property, and the only thing that can do sums on
        // one is the browser: a share of a length is written as the sum the browser takes.
        if self.works_out_a_length(value) {
            return format!("`calc({})`", self.summed(value));
        }
        format!("`${{{written}}}px`")
    }

    /// Whether an expression already carries a length of its own, needing no units joined on.
    fn holds_a_length(&self, value: &ir::Expr) -> bool {
        matches!(value, ir::Expr::Token { .. })
            || matches!(value, ir::Expr::Ref { name, .. } if self.lengths.contains(name))
    }

    /// Whether an expression works a length out from another: a share of one, or a sum of them.
    fn works_out_a_length(&self, value: &ir::Expr) -> bool {
        match value {
            ir::Expr::Binary {
                op, left, right, ..
            } if binary_sign(*op).is_some() => {
                self.holds_a_length(left)
                    || self.holds_a_length(right)
                    || self.works_out_a_length(left)
                    || self.works_out_a_length(right)
            }
            _ => false,
        }
    }

    /// The sum a browser takes: every length written as it stands and everything else interpolated,
    /// with a space either side of each operator, which `calc` requires of a plus and a minus.
    fn summed(&self, value: &ir::Expr) -> String {
        match value {
            ir::Expr::Binary {
                op, left, right, ..
            } if binary_sign(*op).is_some() => format!(
                "{} {} {}",
                self.summed(left),
                binary_sign(*op).unwrap_or("+"),
                self.summed(right)
            ),
            other if self.holds_a_length(other) => format!("${{{}}}", expr::write(other)),
            ir::Expr::Number { value, .. } => emit::number(*value),
            ir::Expr::Int { value, .. } => value.to_string(),
            other => format!("${{{}}}", expr::write(other)),
        }
    }

    /// One attribute's value where CSS wants a length. A token already names one; a plain number
    /// written in the source is points, and CSS reads a bare number as nothing.
    fn length(&self, attribute: &Attribute) -> String {
        let rendered = self.value(attribute);
        if is_plain_number(attribute) {
            // A number the source wrote out is a length CSS can read as written.
            format!("'{rendered}px'")
        } else {
            rendered
        }
    }

    /// One value, whatever kind it is.
    fn one(&self, value: &Value) -> String {
        match value {
            Value::Token { token }
            | Value::Expr {
                expr: Expr::Token { token, .. },
            } => Self::token(token),
            Value::Expr { expr } => expr::write(expr),
            Value::Keyword { keyword } => expr::single_quoted(keyword),
            Value::Width { width } => match width {
                Width::Fit | Width::Fill | Width::FillWhen { .. } => expr::single_quoted("100%"),
                Width::Max { limit } | Width::Fixed { value: limit } => {
                    expr::single_quoted(&format!("{}px", emit::number(*limit)))
                }
                Width::Given { value } | Width::GivenMax { value } => self.given(value),
            },
        }
    }

    /// The text a uniform literal attribute holds, when it holds one.
    fn literal_text(attribute: &Attribute) -> Option<String> {
        if !attribute.is_uniform() {
            return None;
        }
        match attribute.value.base()? {
            Value::Expr {
                expr: Expr::Text { value, .. },
            } => Some(value.clone()),
            Value::Keyword { keyword } => Some(keyword.clone()),
            _ => None,
        }
    }

    /// A value where the template wants text, such as an accessible name.
    fn text_value(value: &Value) -> String {
        match value {
            Value::Expr { expr } => expr::write(expr),
            Value::Keyword { keyword } => quoted(keyword),
            Value::Token { token } => Self::token(token),
            Value::Width { .. } => quoted(""),
        }
    }

    /// A token, as the custom property it becomes.
    ///
    /// A token that varies by width class changes behind the same property, set by the token
    /// stylesheet's container queries, so a component reads the property and never the class.
    fn token(token: &ir::TokenRef) -> String {
        format!("'var({})'", emit::TokenNames::custom_property(token))
    }
}

/// The element a primitive becomes.
/// How wide a generated line is allowed to run before its attributes are each given a line. The
/// same width the other emitters hold to: generated markup is read like any other markup.
const WIDE: usize = 120;

/// An opening tag on one line where it reads on one, and one attribute to a line where it does not,
/// with what closes it on a line of its own — which is how the same tag is written by hand.
/// The waiting mark's arc: a ring of radius ten inside a box of twenty-four, three quarters drawn,
/// stroked two points wide whatever the box is scaled to.
const PROGRESS_ARC: &str = "<circle cx=\"12\" cy=\"12\" r=\"10\" fill=\"none\" stroke=\"currentColor\" \
                            stroke-width=\"2\" stroke-linecap=\"round\" stroke-dasharray=\"47.1 15.7\" \
                            vector-effect=\"non-scaling-stroke\" />";

fn open_tag(w: &mut Writer, tag: &str, attributes: &[String], close: &str) {
    let one = if attributes.is_empty() {
        format!("<{tag}{close}")
    } else {
        format!("<{tag} {}{close}", attributes.join(" "))
    };
    if attributes.is_empty() || one.chars().count() + w.depth() * 2 <= WIDE {
        w.line(one);
        return;
    }
    w.line(format!("<{tag}"));
    w.indented(|w| {
        for attribute in attributes {
            wide_attribute(w, attribute);
        }
    });
    w.line(close.trim_start());
}

/// One attribute, with an object written across lines where the object is what makes it long: a
/// style binding carrying a dozen properties reads down the margin rather than off the screen.
fn wide_attribute(w: &mut Writer, attribute: &str) {
    if attribute.chars().count() + w.depth() * 2 <= WIDE {
        w.line(attribute);
        return;
    }
    let Some((head, rest)) = attribute.split_once("=\"{ ") else {
        w.line(attribute);
        return;
    };
    let Some(inner) = rest.strip_suffix(" }\"") else {
        w.line(attribute);
        return;
    };
    let parts = properties(inner);
    if parts.len() < 2 {
        w.line(attribute);
        return;
    }
    w.line(format!("{head}=\"{{"));
    w.indented(|w| {
        let last = parts.len() - 1;
        for (at, part) in parts.iter().enumerate() {
            w.line(format!("{part}{}", if at == last { "" } else { "," }));
        }
    });
    w.line("}\"");
}

/// An object's properties, split where its brackets and quotes are even.
fn properties(inner: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut depth = 0usize;
    let mut quoted = false;
    let mut start = 0usize;
    for (at, c) in inner.char_indices() {
        match c {
            '\'' => quoted = !quoted,
            '(' | '[' | '{' if !quoted => depth += 1,
            ')' | ']' | '}' if !quoted => depth = depth.saturating_sub(1),
            ',' if depth == 0 && !quoted => {
                out.push(inner[start..at].trim().to_owned());
                start = at + 1;
            }
            _ => {}
        }
    }
    out.push(inner[start..].trim().to_owned());
    out
}

impl Template<'_> {
    /// What one primitive is drawn with: the project's own component where it named one, and the
    /// framework's element where it did not.
    fn tag_of(&self, primitive: Primitive) -> String {
        if let Some(word) = self.words.get(crate::primitive_key(primitive)) {
            return word.clone();
        }
        element_of(primitive).to_owned()
    }
}

fn element_of(primitive: Primitive) -> &'static str {
    match primitive {
        Primitive::Text => "span",
        Primitive::Image => "img",
        Primitive::Button => "button",
        Primitive::Divider => "hr",
        // The waiting mark is drawn, not styled: an arc a stylesheet cannot write.
        Primitive::Progress => "svg",
        // The children a caller passed, which a template writes as the slot it is.
        Primitive::Slot => "slot",
        // Every stack, and both scrolling containers, are a div the stylesheet styles by class.
        Primitive::VStack
        | Primitive::HStack
        | Primitive::ZStack
        | Primitive::List
        | Primitive::Grid
        | Primitive::Scroll
        | Primitive::Flow
        | Primitive::Spacer => "div",
    }
}

/// A component's name as one CSS word: `HighlightRow` reads `highlight-row`.
fn kebab(name: &str) -> String {
    let mut out = String::with_capacity(name.len() + 4);
    for (i, c) in name.chars().enumerate() {
        if c.is_uppercase() {
            if i > 0 {
                out.push('-');
            }
            out.extend(c.to_lowercase());
        } else {
            out.push(c);
        }
    }
    out
}

/// The class a primitive carries, which the generated stylesheet styles once.
fn class_of(primitive: Primitive) -> String {
    format!("weft-{}", primitive.name().to_lowercase())
}

/// The numeric weight a `SwiftUI` weight name stands for, which is what CSS reads.
fn css_weight(attribute: &Attribute) -> String {
    match attribute.value.base() {
        // A weight that depends on a value is a choice between two numbers, which CSS reads as
        // readily as it reads one.
        Some(Value::Expr { expr }) => weight_expr(expr),
        Some(Value::Keyword { keyword }) => weight_number(keyword).to_string(),
        _ => weight_number("regular").to_string(),
    }
}

/// A weight written as an expression, with each keyword in it read as its own number.
fn weight_expr(expr: &Expr) -> String {
    match expr {
        Expr::Keyword { keyword, .. } => weight_number(keyword).to_string(),
        Expr::Conditional {
            condition,
            then,
            otherwise,
            ..
        } => format!(
            "{} ? {} : {}",
            expr::write(condition),
            weight_expr(then),
            weight_expr(otherwise)
        ),
        other => expr::write(other),
    }
}

/// What one weight's name is worth in CSS.
fn weight_number(name: &str) -> u16 {
    match name {
        "thin" => 100,
        "ultraLight" => 200,
        "light" => 300,
        "medium" => 500,
        "semibold" => 600,
        "bold" => 700,
        "heavy" => 800,
        "black" => 900,
        _ => 400,
    }
}

/// Whether an attribute was written as a plain number, which in CSS is a length in nothing at
/// all until it is told what the number counts.
fn is_plain_number(attribute: &Attribute) -> bool {
    matches!(
        attribute.value.base(),
        Some(Value::Expr {
            expr: Expr::Number { .. } | Expr::Int { .. }
        })
    )
}

/// Whether the space around an element was written after its size, which puts it outside.
fn padding_outside(element: &Element) -> bool {
    let ends = |names: &[&str]| {
        element
            .attributes
            .iter()
            .filter(|attribute| names.iter().any(|name| attribute.name.starts_with(name)))
            .map(|attribute| attribute.span.end)
            .max()
    };
    match (ends(&["padding"]), ends(&["width", "height"])) {
        (Some(padded), Some(sized)) => padded > sized,
        _ => false,
    }
}

/// The CSS property a Weft attribute maps to.
fn css_property(name: &str) -> &str {
    match name {
        "spacing" => "gap",
        "padding" => "padding",
        // A side, in the words CSS uses for the reading direction rather than for the screen.
        "padding-top" => "padding-top",
        "padding-bottom" => "padding-bottom",
        "padding-leading" => "padding-inline-start",
        "padding-trailing" => "padding-inline-end",
        "padding-x" => "padding-inline",
        "padding-y" => "padding-block",
        "background" => "background",
        "foreground" | "color" => "color",
        "radius" | "corner-radius" => "border-radius",

        "opacity" => "opacity",
        other => other,
    }
}

/// The handler a tap becomes.
fn action_body(action: &Action) -> String {
    match action {
        Action::Emit { event, args } => {
            let mut arguments = vec![expr::single_quoted(event)];
            arguments.extend(args.iter().map(expr::write));
            format!("emit({})", arguments.join(", "))
        }
        Action::SetState { name, value } => format!("{name} = {}", expr::write(value)),
        Action::ToggleState { name } => format!("{name} = !{name}"),
    }
}

/// The accessibility attributes an element carries.
fn aria(a11y: &Accessibility, interactive: bool, text: &dyn Fn(&Value) -> String) -> Vec<Written> {
    let mut out = Vec::new();
    if a11y.hidden {
        out.push(Written::plain("aria-hidden", "true"));
        return out;
    }
    if let Some(label) = &a11y.label {
        out.push(written_text("aria-label", label, text));
    }
    if let Some(hint) = &a11y.hint {
        out.push(written_text("aria-description", hint, text));
    }
    // The browser's own word for what a thing reads as right now, which a reader announces every
    // time it changes.
    if let Some(value) = &a11y.value {
        out.push(written_text("aria-valuetext", value, text));
    }
    // A control already names itself as one thing, so a group role on it would be wrong.
    if a11y.merge_children && !interactive {
        out.push(Written::plain("role", "group"));
    }
    // A heading a reader lists and jumps between; the level is the page's to refine, and two
    // is where a component's own title sits under the page's.
    if a11y.heading {
        out.push(Written::plain("role", "heading"));
        out.push(Written::plain("aria-level", "2"));
    }
    // A browser walks the page in the order the page is written, and no attribute moves a reader
    // without moving the keyboard with it. What the order says is still said, as the data
    // attribute a page can order its own regions by, so nothing is silently dropped.
    if let Some(order) = &a11y.order {
        out.push(written_text("data-weft-order", order, text));
    }
    // The chosen one of its kind: a control says it is pressed, anything else that it is
    // selected, which is how the browser's readers hear each.
    if let Some(selected) = &a11y.selected {
        let name = if interactive {
            "aria-pressed"
        } else {
            "aria-selected"
        };
        out.push(match selected {
            Value::Expr { expr } => Written::bound(name, expr::write(expr)),
            Value::Keyword { keyword } => Written::plain(name, (keyword != "false").to_string()),
            _ => Written::plain(name, "true"),
        });
    }
    out
}

/// An accessibility attribute, plain where the value is a literal and bound where it is not.
fn written_text(name: &str, value: &Value, text: &dyn Fn(&Value) -> String) -> Written {
    match value {
        Value::Keyword { keyword } => Written::plain(name, keyword.clone()),
        Value::Expr {
            expr: Expr::Text { value, .. },
        } => Written::plain(name, value.clone()),
        other => Written::bound(name, text(other)),
    }
}

/// A run of text, with interpolation, as template content.
fn text_run(parts: &[TextPart], optionals: &[String]) -> String {
    let mut out = String::new();
    for part in parts {
        match part {
            TextPart::Literal { text } => out.push_str(&escape(text)),
            TextPart::Interpolation { expr } => {
                // A value that may be absent draws as nothing rather than as "undefined".
                if ir::draws_optional(expr, optionals) {
                    use std::fmt::Write as _;
                    let _ = write!(out, "{{{{ {} ?? '' }}}}", expr::write(expr));
                } else {
                    out.push_str(&expr::interpolated(expr));
                }
            }
        }
    }
    out
}

/// Escape the three characters that would otherwise be markup.
fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

/// One part of a property built from several: either the same on every render, or not.
enum Piece {
    /// Text this compiler wrote, or a literal the component gave, which never changes.
    Fixed(String),
    /// An expression, which is a hole in a template.
    Changing(String),
}

impl Piece {
    /// A part as the expression compiler wrote it: a quoted literal is fixed, anything else is not.
    fn written(value: String) -> Self {
        let quoted = value.len() > 1
            && value.starts_with('\'')
            && value.ends_with('\'')
            && !value[1..value.len() - 1].contains('\'');
        if quoted {
            Self::Fixed(value.trim_matches('\'').to_owned())
        } else if value
            .chars()
            .all(|c| c.is_ascii_digit() || c == '-' || c == '.')
        {
            Self::Fixed(value)
        } else {
            Self::Changing(value)
        }
    }

    fn is_fixed(&self) -> bool {
        matches!(self, Self::Fixed(_))
    }

    fn plain(&self) -> &str {
        match self {
            Self::Fixed(text) | Self::Changing(text) => text,
        }
    }
}

/// An operator as `calc` writes it, where the operator is arithmetic. Nothing else works a length
/// out from another, so nothing else reaches a sum.
fn binary_sign(op: ir::BinaryOp) -> Option<&'static str> {
    match op {
        ir::BinaryOp::Add => Some("+"),
        ir::BinaryOp::Subtract => Some("-"),
        ir::BinaryOp::Multiply => Some("*"),
        ir::BinaryOp::Divide => Some("/"),
        _ => None,
    }
}
