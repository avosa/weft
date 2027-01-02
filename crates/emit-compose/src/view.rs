//! Writing a Weft view tree as Jetpack Compose.
//!
//! Modifier order matters in Compose, so one order is fixed everywhere: size, then padding, then
//! background, then shape, then semantics. A reader never has to wonder why two components layer
//! differently.

use emit::{TokenNames, Writer, camel_from_kebab, number, quoted};
use ir::{
    Accessibility, Action, Attribute, Element, Expr, Node, Primitive, Target, TextPart, Value,
    Width, WidthClass,
};
use pass::Adapters;

use crate::expr;

/// One loop, as the writer needs it: what it binds, what it walks, and what it draws.
struct Loop<'a> {
    item: &'a str,
    index: Option<&'a str>,
    list: &'a Expr,
    key: &'a Expr,
    body: &'a Node,
}

/// Everything writing a composable needs beyond the tree itself.
pub struct View<'a> {
    /// Whether this writer is drawing the component's own root, which carries the caller's
    /// modifier: positioning a composable is the caller's to do.
    pub root: bool,
    /// What each component name becomes on Android.
    pub adapters: &'a Adapters,
    /// Every token, so one that varies by width class is read as a function of it.
    pub tokens: &'a tokens::TokenSet,
    /// Every prop and derived value that may be absent, so text drawn from one falls back.
    pub optionals: &'a [String],
    /// The names that already hold text, so drawing one needs no template around it.
    pub texts: &'a [String],
    /// Every name that already holds a length, so a size worked out from one is not given units
    /// it already carries.
    pub lengths: &'a [String],
    /// Every prop that is a bare number, so one standing where a length goes is given its units.
    pub numbers: &'a [String],
    /// Whether what is being written sits in a box rather than a row or a column, because a box
    /// has no leftover room and so no weight to give a spacer.
    pub in_box: bool,
    /// Which stack what is being written is the direct child of, where a fill along that stack
    /// is a weight: Compose measures a child that fills before the siblings after it, and the
    /// dialect sizes the fixed ones first, so a filling button beside a chip left the chip no
    /// room at all, and two children told to fill a column's height left the second none.
    pub along: Along,
}

/// The stack an element is a direct child of, by the axis a fill becomes a weight along.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Along {
    #[default]
    None,
    Row,
    Column,
}

impl View<'_> {
    /// The same writer, for everything inside the root.
    fn inside(&self) -> Self {
        self.inside_of(self.in_box)
    }

    /// The same writer, one level in, saying whether that level is a box.
    fn inside_of(&self, in_box: bool) -> Self {
        self.inside_in(in_box, false)
    }

    /// The same writer, one level in, saying whether that level is a box or a row.
    fn inside_in(&self, in_box: bool, in_row: bool) -> Self {
        self.inside_stack(in_box, in_row, false)
    }

    /// The same writer, one level in, saying whether that level is a box, a row or a column.
    fn inside_stack(&self, in_box: bool, in_row: bool, in_column: bool) -> Self {
        let along = if in_row {
            Along::Row
        } else if in_column {
            Along::Column
        } else {
            Along::None
        };
        Self {
            root: false,
            adapters: self.adapters,
            tokens: self.tokens,
            optionals: self.optionals,
            texts: self.texts,
            lengths: self.lengths,
            numbers: self.numbers,
            in_box,
            along,
        }
    }

    fn in_row(&self) -> bool {
        self.along == Along::Row
    }

    fn in_column(&self) -> bool {
        self.along == Along::Column
    }

    /// Write one node.
    /// A grid's children as cells. A choice stands outside the cells it chooses between, so
    /// an arm that draws nothing takes no cell, and each view an arm draws takes one of its
    /// own: an `item` around the choice would leave a hole, or fold two tiles into one cell.
    fn cells(&self, w: &mut Writer, node: &Node) {
        match node {
            Node::Each { .. } => self.node(w, node, true),
            Node::Fragment { children, .. } => {
                for child in children {
                    self.cells(w, child);
                }
            }
            Node::Conditional {
                branches, fallback, ..
            } => {
                for (i, branch) in branches.iter().enumerate() {
                    let keyword = if i == 0 { "if" } else { "} else if" };
                    w.line(format!("{keyword} ({}) {{", expr::write(&branch.condition)));
                    w.indented(|w| self.cells(w, &branch.body));
                }
                match fallback {
                    Some(fallback) => {
                        w.line("} else {");
                        w.indented(|w| self.cells(w, fallback));
                        w.line("}");
                    }
                    None => w.line("}"),
                }
            }
            _ => {
                w.line("item {");
                w.indented(|w| self.node(w, node, true));
                w.line("}");
            }
        }
    }

    pub fn node(&self, w: &mut Writer, node: &Node, lazy: bool) {
        match node {
            Node::Element { element } => self.element(w, element),
            Node::Text { parts, .. } => {
                w.line(format!(
                    "Text({})",
                    text_literal(parts, self.optionals, self.texts)
                ));
            }
            Node::Conditional {
                branches, fallback, ..
            } => {
                // A conditional at the root is a choice between roots: whichever arm draws is the
                // component's own outermost element, so the caller's modifier belongs on it.
                for (i, branch) in branches.iter().enumerate() {
                    let keyword = if i == 0 { "if" } else { "} else if" };
                    w.line(format!("{keyword} ({}) {{", expr::write(&branch.condition)));
                    w.indented(|w| self.node(w, &branch.body, lazy));
                }
                match fallback {
                    Some(fallback) => {
                        w.line("} else {");
                        w.indented(|w| self.node(w, fallback, lazy));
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
                let loop_ = Loop {
                    item,
                    index: index.as_deref(),
                    list,
                    key,
                    body,
                };
                self.each(w, &loop_, lazy);
            }
            Node::Adaptive {
                arms, by_window, ..
            } => {
                let read = if *by_window {
                    "weftWindowWidth"
                } else {
                    "weftWidth"
                };
                w.line(format!("when ({read}) {{"));
                w.indented(|w| {
                    // Every class gets a branch, grouped by the arm it inherits, so a class
                    // between two written arms draws the smaller one rather than nothing.
                    for (classes, body) in arms.groups() {
                        let names: Vec<String> = classes
                            .iter()
                            .map(|class| format!("WeftWidthClass.{}", pascal(*class)))
                            .collect();
                        w.line(format!("{} -> {{", names.join(", ")));
                        w.indented(|w| self.inside().node(w, body, lazy));
                        w.line("}");
                    }
                });
                w.line("}");
            }
            Node::Fragment { children, .. } => {
                for child in children {
                    self.inside().node(w, child, lazy);
                }
            }
        }
    }

    /// One item per element of a list, lazily inside a lazy container.
    fn each(&self, w: &mut Writer, loop_: &Loop<'_>, lazy: bool) {
        let Loop {
            item,
            index,
            list,
            key,
            body,
        } = *loop_;
        // A run of numbers is walked in brackets: `(0 until n).forEach`, because `until` binds
        // looser than the call and `0 until n.forEach` reads as a walk of the end alone.
        let list = match list {
            Expr::Range { .. } => format!("({})", expr::write(list)),
            other => expr::write(other),
        };
        if lazy {
            let identity = key_lambda(key, item);
            match index {
                Some(index) => {
                    w.line(format!("itemsIndexed({list}) {{ {index}, {item} ->"));
                }
                None => w.line(format!("items({list}, key = {identity}) {{ {item} ->")),
            }
            w.indented(|w| self.inside().node(w, body, false));
            w.line("}");
            return;
        }
        match index {
            Some(index) => {
                w.line(format!("{list}.forEachIndexed {{ {index}, {item} ->"));
            }
            None => w.line(format!("{list}.forEach {{ {item} ->")),
        }
        w.indented(|w| self.inside().node(w, body, false));
        w.line("}");
    }

    /// Write one element, its children and its modifier.
    fn element(&self, w: &mut Writer, element: &Element) {
        // What moves when something changes: Compose draws the subtree against the value, and
        // moves between one drawing and the next when that value is not what it was.
        if let Some(duration) = element.attribute("motion") {
            let moved = element
                .attribute("motion-value")
                .map_or_else(|| "Unit".to_owned(), |value| self.value(value));
            // A curve a design names is the one the change follows; without one a change eases
            // in and out, as it does on every target.
            let eased = element
                .attribute("curve")
                .map_or_else(|| "WeftEase.inOut".to_owned(), |curve| self.value(curve));
            let spec = format!(
                "tween(({}).toInt(), easing = {eased})",
                self.value(duration)
            );
            let between = format!("fadeIn({spec}) togetherWith fadeOut({spec})");
            // The caller's own modifier rides the outermost thing, which is the motion when
            // there is one, so a component that moves is still placed by whoever draws it.
            let carried = if self.root {
                "modifier = modifier, "
            } else {
                ""
            };
            w.line(format!(
                "AnimatedContent({carried}targetState = {moved}, transitionSpec = {{ {between} }}, label = \"motion\") {{ _ ->"
            ));
            w.indented(|w| self.inside().drawn(w, element));
            w.line("}");
            return;
        }
        self.drawn(w, element);
    }

    /// The element itself, without the motion around it.
    fn drawn(&self, w: &mut Writer, element: &Element) {
        // What is drawn over it, at the size it ended up. This platform has no modifier for that,
        // so it is a box holding both: the thing itself decides the size, and the layer over it is
        // placed inside that without being allowed to grow it, which `matchParentSize` is for.
        if let Some(over) = &element.overlay {
            let where_in = over
                .alignment
                .as_deref()
                .map(|named| format!("contentAlignment = {}", Self::alignment_of(named)))
                .unwrap_or_default();
            // Along a row the box is the row's child, so the weight that fills across is the
            // box's; the thing inside it fills the box rather than weighing a row it is not in.
            let mut weight = if self.in_row() && !self.root {
                Self::row_weight(element)
            } else {
                Vec::new()
            };
            if self.in_column() && !self.root {
                weight.extend(Self::column_weight(element));
            }
            let modifier = if weight.is_empty() {
                String::new()
            } else {
                format!(
                    "{}modifier = Modifier{}",
                    if where_in.is_empty() { "" } else { ", " },
                    weight.join("")
                )
            };
            w.line(format!("Box({where_in}{modifier}) {{"));
            w.indented(|w| {
                let inner = self.inside_in(true, false);
                inner.bare(w, element);
                inner.node(w, &over.body, false);
            });
            w.line("}");
            return;
        }
        self.bare(w, element);
    }

    /// The element with nothing drawn over it, and above it the name this platform gives a place
    /// inside a box. The words differ by platform — `leading` is `CenterStart` here — so the
    /// translation lives with the emitter rather than in what an author writes.
    fn alignment_of(named: &str) -> String {
        let held = match named {
            "leading" => "CenterStart",
            "trailing" => "CenterEnd",
            "top" => "TopCenter",
            "bottom" => "BottomCenter",
            "topLeading" | "top-leading" => "TopStart",
            "topTrailing" | "top-trailing" => "TopEnd",
            "bottomLeading" | "bottom-leading" => "BottomStart",
            "bottomTrailing" | "bottom-trailing" => "BottomEnd",
            _ => "Center",
        };
        format!("Alignment.{held}")
    }

    /// The element with nothing drawn over it.
    fn bare(&self, w: &mut Writer, element: &Element) {
        match element.kind.primitive() {
            Some(primitive) => self.primitive(w, element, primitive),
            None => self.component(w, element),
        }
    }

    /// A primitive, in the real Compose component it maps to.
    /// A control is whatever it draws: a box that answers a tap, dimmed while pressed.
    fn button(&self, w: &mut Writer, element: &Element, modifier: &[String]) {
        // A control is whatever it draws, as it is on the reference platform. Material's
        // own `Button` would paint a filled pill, its elevation and its padding behind
        // the arrangement, so a box that answers a tap is the honest spelling, with the
        // ripple left off because no other client has one.
        let action = element
            .handler("tap")
            .map_or_else(|| "{}".to_owned(), |handler| action_body(&handler.action));
        let mut parts = modifier.to_vec();
        // A control that is there but cannot be acted on: Compose says it on the gesture
        // itself, which is the one place that both stops the tap and tells accessibility.
        let enabled = element
            .attribute("disabled")
            .map_or_else(String::new, |disabled| {
                format!("enabled = !({}), ", self.value(disabled))
            });
        // A second tap answered as well is the gesture detector, which waits out the
        // beat a second tap would land in before it calls the single.
        let clickable = match element.handler("double-tap") {
            Some(twice) => format!(
                ".pointerInput(Unit) {{ detectTapGestures(onDoubleTap = {}, onTap = {}) }}",
                action_body(&twice.action),
                action
            ),
            None => format!(
                ".clickable({enabled}interactionSource = pressSource, indication = null, \
                     onClick = {action})"
            ),
        };
        // The one pressed look on every target: the box dims to six tenths while the
        // finger is down and eases back, read off the same source the tap is.
        let presses = element.handler("double-tap").is_none();
        let rest = element.attribute("disabled").map_or_else(
            || "if (pressed) 0.6f else 1f".to_owned(),
            |disabled| {
                format!(
                    "if ({}) 0.4f else if (pressed) 0.6f else 1f",
                    self.value(disabled)
                )
            },
        );
        // A keyboard or a remote reaching the control wears the ring the web's focus ring is.
        let dimmed = if presses {
            format!(
                ".alpha(animateFloatAsState({rest}, tween(120, easing = WeftEase.inOut), label = \
                 \"press\").value).focusable(interactionSource = pressSource).then(if (focused) \
                 Modifier.border(2.dp, WeftFocus.ring) else Modifier)"
            )
        } else {
            String::new()
        };
        match parts
            .iter()
            .position(|part| part.starts_with("modifier = "))
        {
            Some(at) => {
                parts[at].push_str(&clickable);
                parts[at].push_str(&dimmed);
            }
            None => parts.push(format!("modifier = Modifier{clickable}{dimmed}")),
        }
        let mut arguments = parts;
        arguments.push("contentAlignment = Alignment.Center".to_owned());
        if presses {
            w.line("run {");
            w.indented(|w| {
                w.line("val pressSource = remember { MutableInteractionSource() }");
                w.line("val pressed by pressSource.collectIsPressedAsState()");
                w.line("val focused by pressSource.collectIsFocusedAsState()");
            });
        }
        Self::call_open(w, "Box", &arguments);
        w.indented(|w| {
            for child in &element.children {
                self.inside().node(w, child, false);
            }
        });
        w.line("}");
        if presses {
            w.line("}");
        }
    }

    fn primitive(&self, w: &mut Writer, element: &Element, primitive: Primitive) {
        let modifier = self.modifier(element);
        match primitive {
            Primitive::VStack | Primitive::HStack | Primitive::ZStack => {
                self.stack(w, element, primitive, &modifier);
            }
            // A row whose children wrap at its edge. The spacing is the same both ways, as it is
            // on the other two targets: a wrapped line sits a gap under the one above it.
            Primitive::Flow => {
                let mut arguments = element
                    .attribute("spacing")
                    .map_or_else(Vec::new, |spacing| {
                        vec![format!("spacing = {}", self.length(spacing))]
                    });
                arguments.extend(modifier.iter().cloned());
                Self::call_open(w, "WeftFlow", &arguments);
                w.indented(|w| {
                    for child in &element.children {
                        // A wrapped line is a row of its own, so a child of a flow is a child of
                        // a row: greed along it is a weight, as it is in any other row.
                        self.inside_stack(false, true, false).node(w, child, false);
                    }
                });
                w.line("}");
            }
            Primitive::Text
            | Primitive::Image
            | Primitive::Spacer
            | Primitive::Divider
            | Primitive::Progress
            | Primitive::Slot => {
                self.leaf(w, element, primitive, &modifier);
            }
            // A grid of equal columns, which Compose names by its cell count.
            Primitive::Grid => {
                let columns = element
                    .attribute("columns")
                    .map_or_else(|| "2".to_owned(), |value| self.value(value));
                let spacing = element
                    .attribute("spacing")
                    .map_or_else(|| "0.dp".to_owned(), |value| self.length(value));
                let mut arguments = vec![
                    format!("columns = GridCells.Fixed({columns})"),
                    format!("horizontalArrangement = Arrangement.spacedBy({spacing})"),
                    format!("verticalArrangement = Arrangement.spacedBy({spacing})"),
                ];
                arguments.extend(modifier.clone());
                Self::call_open(w, "LazyVerticalGrid", &arguments);
                // A lazy grid's scope holds items, not views: a loop is `items` already, and
                // every view written straight into the grid rides in an `item` of its own.
                w.indented(|w| {
                    for child in &element.children {
                        self.inside().cells(w, child);
                    }
                });
                w.line("}");
            }
            Primitive::List => {
                let mut arguments = Vec::new();
                if let Some(spacing) = element.attribute("spacing") {
                    arguments.push(format!(
                        "verticalArrangement = Arrangement.spacedBy({})",
                        self.length(spacing)
                    ));
                }
                arguments.extend(modifier.clone());
                Self::call_open(w, "LazyColumn", &arguments);
                w.indented(|w| {
                    for child in &element.children {
                        self.inside().node(w, child, true);
                    }
                });
                w.line("}");
            }
            Primitive::Button => self.button(w, element, &modifier),
            Primitive::Scroll => self.scroll(w, element),
        }
    }

    /// A primitive that draws no view tree inside it.
    /// A run of text, with everything said about how it reads.
    fn text(&self, w: &mut Writer, element: &Element, modifier: &[String]) {
        let content = element
            .children
            .iter()
            .find_map(|child| match child {
                Node::Text { parts, .. } => Some(text_literal(parts, self.optionals, self.texts)),
                _ => None,
            })
            .unwrap_or_else(|| quoted(""));
        let mut arguments = vec![content];
        // Digits held to one width are a feature of the face rather than a thing said beside the
        // text, so they are written into the style this target is given rather than as an
        // argument of their own — which is not one a text takes.
        let lined = element.attribute("digits").is_some();
        if let Some(style) = element
            .attribute("type")
            .or(element.attribute("text-style"))
        {
            let named = self.value(style);
            arguments.push(if lined {
                format!("style = {named}.copy(fontFeatureSettings = \"tnum\")")
            } else {
                format!("style = {named}")
            });
        } else if lined {
            arguments.push(
                "style = LocalTextStyle.current.copy(fontFeatureSettings = \"tnum\")".to_owned(),
            );
        }
        if let Some(color) = element
            .attribute("foreground")
            .or(element.attribute("color"))
        {
            arguments.push(format!("color = {}", self.value(color)));
        }
        if let Some(weight) = element.attribute("weight") {
            arguments.push(format!(
                "fontWeight = {}",
                chosen(weight, &|name| format!(
                    "FontWeight.{}",
                    compose_weight(name)
                ))
            ));
        }
        // How far apart the lines of a paragraph sit, and how far apart its letters do.
        if let Some(spacing) = element.attribute("line-spacing") {
            arguments.push(format!("lineHeight = {}", self.text_length(spacing)));
        }
        if let Some(tracking) = element.attribute("tracking") {
            arguments.push(format!("letterSpacing = {}", self.text_length(tracking)));
        }
        if let Some(limit) = element.attribute("line-limit") {
            arguments.push(format!("maxLines = {}", self.value(limit)));
            arguments.push("overflow = TextOverflow.Ellipsis".to_owned());
        }
        // How the lines of a paragraph sit against each other, which Compose names on the text
        // rather than on the box around it.
        if let Some(align) = element.attribute("align") {
            arguments.push(format!(
                "textAlign = TextAlign.{}",
                match keyword_of(align).as_str() {
                    "leading" => "Start".to_owned(),
                    "trailing" => "End".to_owned(),
                    other => pascal_word(other),
                }
            ));
        }
        // A frame centres what it holds on the reference, and a text in Compose starts at the top
        // left of its box: held to a stated width its lines centre, and held to a stated height
        // it sits halfway down. Lettering on a logo drawn in a corner of its own screen is what
        // this was without.
        let sized = |name: &str| {
            element.attribute(name).is_some_and(|attribute| {
                matches!(
                    attribute.value.base(),
                    Some(Value::Width {
                        width: Width::Fixed { .. } | Width::Given { .. } | Width::Fill
                    })
                )
            })
        };
        if sized("width") && element.attribute("align").is_none() {
            arguments.push("textAlign = TextAlign.Center".to_owned());
        }
        let mut modifier = modifier.to_vec();
        if sized("height")
            && let Some(part) = modifier
                .iter_mut()
                .find(|part| part.starts_with("modifier = "))
        {
            part.push_str(".wrapContentHeight(Alignment.CenterVertically)");
        }
        arguments.extend(modifier);
        Self::call(w, "Text", &arguments);
    }

    /// The modifier chain with a twenty-point size innermost, where the element names no size of
    /// its own: the waiting mark's default, the same on every target.
    fn sized_twenty(element: &Element, modifier: &[String]) -> Vec<String> {
        if element.attribute("width").is_some() || element.attribute("height").is_some() {
            return modifier.to_vec();
        }
        match modifier {
            [] => vec!["modifier = Modifier.size(20.dp)".to_owned()],
            [chain] => vec![format!("{chain}.size(20.dp)")],
            many => many.to_vec(),
        }
    }

    fn leaf(&self, w: &mut Writer, element: &Element, primitive: Primitive, modifier: &[String]) {
        match primitive {
            Primitive::Text => self.text(w, element, modifier),
            Primitive::Image => {
                let mut arguments = Vec::new();
                if let Some(url) = element.attribute("url") {
                    arguments.push(format!("url = {}", self.value(url)));
                }
                if let Some(name) = element.attribute("name") {
                    arguments.push(format!("name = {}", self.value(name)));
                }
                arguments.push(format!(
                    "contentDescription = {}",
                    element
                        .a11y
                        .label
                        .as_ref()
                        .map_or_else(|| "null".to_owned(), |label| self.text_value(label))
                ));
                if let Some(fit) = element.attribute("fit") {
                    arguments.push(format!("fit = WeftFit.{}", pascal_word(&keyword_of(fit))));
                }
                arguments.extend(modifier.to_vec());
                Self::call(w, "WeftImage", &arguments);
            }
            Primitive::Spacer => {
                // A spacer takes whatever room is left, which is `weight` in a row or a column.
                // A box has no room left over and no weight to give, so there a spacer fills.
                if self.in_box {
                    w.line("Spacer(Modifier.fillMaxSize())");
                } else {
                    w.line("Spacer(Modifier.weight(1f))");
                }
            }
            // The children a caller passed, which Compose takes as a composable parameter.
            Primitive::Slot => {
                // A slot the caller fills once per item takes that item's place with it, and a
                // slot with a name is its own block, filled on its own at the call site.
                let call = if let Some(name) = element.slot_name() {
                    format!("{name}()")
                } else {
                    element.attribute("index").map_or_else(
                        || "content()".to_owned(),
                        |index| format!("content({})", self.value(index)),
                    )
                };
                // A slot that asks for room of its own, a share of the row or the whole height,
                // is a box with those modifiers and the caller's children inside: the lambda
                // itself takes none, so without the box the room asked for was simply dropped.
                if modifier.is_empty() {
                    w.line(call);
                } else {
                    Self::call_open(w, "Box", modifier);
                    w.indented(|w| w.line(call));
                    w.line("}");
                }
            }
            // A rule is drawn in the colour it is given, and in the separator token where it is
            // given none; Material's default was the device theme's outline, a third grey beside
            // SwiftUI's and the web's.
            Primitive::Divider => {
                let ink = element
                    .attribute("foreground")
                    .or(element.attribute("color"))
                    .map_or_else(|| "WeftColor.separator".to_owned(), |ink| self.value(ink));
                let mut arguments = vec![format!("color = {ink}"), "thickness = 1.dp".to_owned()];
                arguments.extend(modifier.to_vec());
                Self::call(w, "HorizontalDivider", &arguments);
            }
            Primitive::Progress => {
                let color = element
                    .attribute("foreground")
                    .or(element.attribute("color"))
                    .map_or_else(|| "WeftColor.ink".to_owned(), |color| self.value(color));
                let mut arguments = vec![format!("color = {color}")];
                arguments.extend(Self::sized_twenty(element, modifier));
                Self::call(w, "WeftProgress", &arguments);
            }
            // Only a leaf reaches here; the containers are written above.
            _ => {}
        }
    }

    /// The padding arguments a component asked for, among the sides given.
    fn padded(&self, element: &Element, sides: &[(&str, &str)]) -> Vec<String> {
        sides
            .iter()
            .filter_map(|(name, argument)| {
                element
                    .attribute(name)
                    .map(|attribute| format!("{argument} = {}", self.length(attribute)))
            })
            .collect()
    }

    /// A scroll, which Compose spells as a stack that scrolls.
    /// A scroll, which Compose spells as a stack that scrolls.
    fn scroll(&self, w: &mut Writer, element: &Element) {
        // Which way it scrolls names both the modifier and the side spacing falls on.
        let across = element
            .attribute("axis")
            .is_some_and(|axis| format!("{axis:?}").contains("horizontal"));
        let way = if across { "horizontal" } else { "vertical" };
        // A scroll that opens on its newest line holds its content at the far end and rides the
        // state to the end as the content grows. The state is named for that: nothing else needs
        // it, so nothing else is given it.
        let far = element.attribute("anchor").is_some();
        let state = if far {
            w.line("val weftScroll = rememberScrollState()");
            w.line("LaunchedEffect(weftScroll.maxValue) {");
            w.indented(|w| w.line("weftScroll.scrollTo(weftScroll.maxValue)"));
            w.line("}");
            "weftScroll".to_owned()
        } else {
            "rememberScrollState()".to_owned()
        };
        // Positioning a component is the caller's to do, so at a component's root the scroll is
        // hung off the modifier it was handed rather than off a fresh one.
        let base = if self.root { "modifier" } else { "Modifier" };
        // A scroll is still an element with a width, and this built its own chain without asking:
        // a component that said it fills filled on the other targets and not here, so the same
        // component was two widths.
        let own: String = element
            .attribute("width")
            .map(|width| self.width_parts(width, element).join(""))
            .unwrap_or_default();
        let height: String = element
            .attribute("height")
            .map(|held| self.height_parts(held).join(""))
            .unwrap_or_default();
        // A scroll gives way before its neighbours do: inside a column it takes at most the room
        // left over, rather than the room its content wants. Without this a sheet whose rows
        // scroll above a foot pushed the foot off the bottom and the last row could not be
        // reached — the reader scrolled and the list ended early.
        let gives_way = if self.in_column() && !self.root && element.attribute("height").is_none() {
            ".weight(1f, fill = false)"
        } else {
            ""
        };
        let mut arguments = vec![format!(
            "modifier = {base}.{way}Scroll({state}){own}{height}{gives_way}"
        )];
        let held = if across { "End" } else { "Bottom" };
        match (element.attribute("spacing"), far) {
            (Some(spacing), true) => arguments.push(format!(
                "{way}Arrangement = Arrangement.spacedBy({}, Alignment.{held})",
                self.length(spacing)
            )),
            (Some(spacing), false) => arguments.push(format!(
                "{way}Arrangement = Arrangement.spacedBy({})",
                self.length(spacing)
            )),
            (None, true) => arguments.push(format!("{way}Arrangement = Arrangement.{held}")),
            (None, false) => {}
        }
        // A scroll is a column, and a column says where its children sit across its own axis
        // rather than leaving it to the platform: this one built its arguments by hand and never
        // said it, so a scrolling page started its children here and centred them elsewhere.
        if across {
            // A scroll that runs sideways starts its content at the near edge, which is where a
            // scroll view puts it everywhere; centring a strip narrower than its window would
            // float it in the middle of a rail.
            arguments.push("horizontalAlignment = Alignment.Start".to_owned());
        } else {
            arguments.push(match element.attribute("align") {
                Some(align) => format!(
                    "horizontalAlignment = Alignment.{}",
                    match keyword_of(align).to_lowercase().as_str() {
                        "leading" => "Start".to_owned(),
                        "trailing" => "End".to_owned(),
                        other => pascal_word(other),
                    }
                ),
                None => "horizontalAlignment = Alignment.CenterHorizontally".to_owned(),
            });
        }
        Self::call_open(w, "Column", &arguments);
        w.indented(|w| {
            for child in &element.children {
                self.inside().node(w, child, false);
            }
        });
        w.line("}");
    }

    /// Turned once and left there, which is arrangement rather than animation.
    fn turned(&self, element: &Element) -> Vec<String> {
        element
            .attribute("rotation")
            .map(|rotation| vec![format!(".rotate({})", self.fraction(rotation))])
            .unwrap_or_default()
    }

    /// Drawn bigger or smaller than the room it was given, which is not a layout change.
    fn scaled(&self, element: &Element) -> Vec<String> {
        element
            .attribute("scale")
            .map(|scale| vec![format!(".scale({})", self.fraction(scale))])
            .unwrap_or_default()
    }

    /// Nudged from where the layout put it.
    fn nudged(&self, element: &Element) -> Vec<String> {
        if element.attribute("nudge-x").is_none() && element.attribute("nudge-y").is_none() {
            return Vec::new();
        }
        // The units go on the whole of what says how far, not on the end of it. A value that is
        // one thing or another put `.dp` on only the last branch; a value worked out put it on
        // the last term, so `run / 2 - through * run` became a number times a length. Anything
        // but a single term is bracketed, which is the only thing that holds for both.
        let at = |name: &str| {
            element.attribute(name).map_or_else(
                || "0".to_owned(),
                |found| {
                    let written = self.value(found);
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
        vec![format!(
            ".offset(x = {}.dp, y = {}.dp)",
            at("nudge-x"),
            at("nudge-y")
        )]
    }

    /// The depth under something. Compose takes an elevation and tints the two lights it casts
    /// with, which is the nearest thing it has to a coloured shadow.
    fn shadowed(&self, element: &Element) -> Vec<String> {
        let Some(colour) = element.attribute("shadow") else {
            return Vec::new();
        };
        let shape = element
            .attribute("radius")
            .or(element.attribute("corner-radius"))
            .map_or_else(
                || "RectangleShape".to_owned(),
                |radius| format!("RoundedCornerShape({})", self.radius(radius)),
            );
        let spread = element
            .attribute("shadow-radius")
            .map_or_else(|| "0".to_owned(), |found| self.value(found));
        vec![format!(
            ".shadow(elevation = {spread}.dp, shape = {shape}, ambientColor = {0}, \
             spotColor = {0})",
            self.value(colour)
        )]
    }

    /// A column, a row or a box, with the arrangement its spacing asks for.
    /// Whether the stack was given a measure along its own axis: a width for a row, a height
    /// for a column. Fitting its content is no measure.
    fn measured_along(element: &Element, primitive: Primitive) -> bool {
        let name = if primitive == Primitive::VStack {
            "height"
        } else {
            "width"
        };
        element.attribute(name).is_some_and(|attribute| {
            !matches!(
                attribute.value.base(),
                Some(Value::Width { width: Width::Fit })
            )
        })
    }

    fn stack(&self, w: &mut Writer, element: &Element, primitive: Primitive, modifier: &[String]) {
        let name = match primitive {
            Primitive::VStack => "Column",
            Primitive::HStack => "Row",
            _ => "Box",
        };
        let mut arguments = Vec::new();
        arguments.extend(modifier.to_vec());
        // A stack given a measure along its own axis centres its children in it, as the
        // dialect's stack does: a row forty-two wide holding one mark holds it in the middle. A
        // row here starts its children at the edge, so a mark on a disc sat at the disc's edge.
        // Where the author said where the frame holds its content, that word is kept instead.
        let centred = primitive != Primitive::ZStack
            && element.attribute("frame-align").is_none()
            && Self::measured_along(element, primitive);
        if primitive != Primitive::ZStack {
            let (axis, middle) = if primitive == Primitive::VStack {
                ("vertical", "CenterVertically")
            } else {
                ("horizontal", "CenterHorizontally")
            };
            match (element.attribute("spacing"), centred) {
                (Some(spacing), true) => arguments.push(format!(
                    "{axis}Arrangement = Arrangement.spacedBy({}, Alignment.{middle})",
                    self.length(spacing)
                )),
                (Some(spacing), false) => arguments.push(format!(
                    "{axis}Arrangement = Arrangement.spacedBy({})",
                    self.length(spacing)
                )),
                (None, true) => arguments.push(format!("{axis}Arrangement = Arrangement.Center")),
                (None, false) => {}
            }
        }
        // A stack that says nothing about where its children sit across its axis is centred:
        // that is what the dialect's own stack means, and it is the one thing the two platforms
        // disagree about by default — a column starts its children here and centres them there,
        // so an empty page's button sat left of its own words on one client and under them on
        // the other. Saying it on every stack is what makes the two the same.
        if element.attribute("align").is_none() {
            match primitive {
                Primitive::VStack => {
                    let held = "horizontalAlignment = Alignment.CenterHorizontally".to_owned();
                    arguments.push(held);
                }
                Primitive::HStack => {
                    arguments.push("verticalAlignment = Alignment.CenterVertically".to_owned());
                }
                // A stack of layers centres them, which is what it does on the reference; left
                // to a box's own default every layer sat in the top left corner of the box it was
                // given, so a mark on a disc was a mark in the corner of a disc.
                Primitive::ZStack => {
                    arguments.push("contentAlignment = Alignment.Center".to_owned());
                }
                _ => {}
            }
        }
        if let Some(align) = element.attribute("align") {
            // Compose names a one-axis alignment by that axis, and a box's by both, so the same
            // word is a different name in each place.
            // A corner arrives as it was written, which is camel case in a Swift source and
            // hyphenated in a template; both are one word once the shape is taken out.
            let word = keyword_of(align).to_lowercase().replace(['-', '_'], "");
            arguments.push(match primitive {
                Primitive::VStack => format!(
                    "horizontalAlignment = Alignment.{}",
                    match word.as_str() {
                        "leading" => "Start".to_owned(),
                        "trailing" => "End".to_owned(),
                        "center" => "CenterHorizontally".to_owned(),
                        other => pascal_word(other),
                    }
                ),
                Primitive::HStack => format!(
                    "verticalAlignment = Alignment.{}",
                    match word.as_str() {
                        "center" => "CenterVertically".to_owned(),
                        other => pascal_word(other),
                    }
                ),
                // A box aligns on both axes at once, and Compose names a corner by its vertical
                // edge then its horizontal one, with start and end rather than leading and
                // trailing.
                _ => format!(
                    "contentAlignment = Alignment.{}",
                    match word.as_str() {
                        "leading" => "CenterStart".to_owned(),
                        "trailing" => "CenterEnd".to_owned(),
                        "topleading" => "TopStart".to_owned(),
                        "toptrailing" => "TopEnd".to_owned(),
                        "bottomleading" => "BottomStart".to_owned(),
                        "bottomtrailing" => "BottomEnd".to_owned(),
                        // One edge of a box is still a corner in Compose: the other axis centres.
                        "top" => "TopCenter".to_owned(),
                        "bottom" => "BottomCenter".to_owned(),
                        other => pascal_word(other),
                    }
                ),
            });
        }
        Self::call_open(w, name, &arguments);
        let in_box = primitive == Primitive::ZStack;
        let in_row = primitive == Primitive::HStack;
        let in_column = primitive == Primitive::VStack;
        w.indented(|w| {
            for child in &element.children {
                self.inside_stack(in_box, in_row, in_column)
                    .node(w, child, false);
            }
        });
        w.line("}");
    }

    /// A registered component or an extern, in whatever it was declared as on Android.
    fn component(&self, w: &mut Writer, element: &Element) {
        let name = element.kind.name();
        let symbol = self
            .adapters
            .get(name)
            .and_then(|adapter| adapter.symbol(&Target::known(Target::ANDROID)))
            .unwrap_or(name);
        // A qualified name is imported in full and called by its last segment.
        let symbol = symbol.rsplit('.').next().unwrap_or(symbol);
        let mut arguments: Vec<String> = element
            .attributes
            .iter()
            .filter(|attribute| !ir::placement(&attribute.name))
            .map(|attribute| {
                // Weft counts in one number type, and Kotlin reads `20` as an `Int`. Everything a
                // component is given is that number type, except the few things that are counts.
                let wants = self
                    .adapters
                    .get(name)
                    .map_or(pass::Wants::Value, |adapter| adapter.wants(&attribute.name));
                let counted = wants == pass::Wants::Count
                    || matches!(attribute.name.as_str(), "line-limit" | "lineLimit");
                let value = match (counted, attribute.value.base()) {
                    (false, Some(Value::Expr { expr })) => {
                        as_number(expr).unwrap_or_else(|| self.value(attribute))
                    }
                    _ => self.value(attribute),
                };
                // A length is a number of density-independent pixels here, so the declaration
                // saying so is what writes the unit rather than each component remembering to.
                // A conditional length takes the unit once, outside: Kotlin reads `.dp` on the
                // last arm alone, which left the other arm a bare number.
                let value = if wants == pass::Wants::Length {
                    match attribute.value.base() {
                        Some(Value::Expr { expr })
                            if let Some(choice) = self.length_or_nothing(expr) =>
                        {
                            choice
                        }
                        Some(Value::Expr {
                            expr: Expr::Conditional { .. },
                        }) => {
                            format!("({}).dp", self.value(attribute))
                        }
                        _ => format!("{}.dp", value.trim_end_matches(".0")),
                    }
                } else {
                    value
                };
                format!("{} = {}", camel_from_kebab(&attribute.name), value)
            })
            .collect();
        // A component declares its events as callbacks, so a handler on one is an argument.
        arguments.extend(element.handlers.iter().map(|handler| {
            format!(
                "on{} = {}",
                emit::upper_camel(&handler.event),
                action_body(&handler.action)
            )
        }));
        // What stands around a component is what stands around any element: its weight along
        // the stack it sits in, its nudge, its share, its ground and its padding. A chain of its
        // own here once knew only the sizes, so two components filling a row left the second
        // nothing and a nudge on one went nowhere.
        arguments.extend(self.modifier(element));
        if element.children.is_empty() {
            Self::call(w, symbol, &arguments);
            return;
        }
        Self::call_open(w, symbol, &arguments);
        w.indented(|w| {
            for child in &element.children {
                self.inside().node(w, child, false);
            }
        });
        w.line("}");
    }

    /// The one `modifier = Modifier...` argument an element needs, or nothing.
    /// The weight a row's child takes for filling across, where it fills: its own width, or
    /// the width of the label a button holds. A weight is measured after the siblings that
    /// have a size of their own, which is the order the dialect lays a row out in.
    /// Whether a stack is greedy across, which is to say as wide as it is offered: a row holding
    /// a spacer is, and so is a stack holding such a row, because a spacer is greedy on every
    /// platform and a stack is as wide as its widest child. Nothing sized by hand is read.
    fn greedy_across(element: &Element) -> bool {
        Self::greedy(element, true)
    }

    /// The same, down: a column holding a spacer is as tall as it is offered, and so is a stack
    /// holding such a column.
    fn greedy_along(element: &Element) -> bool {
        Self::greedy(element, false)
    }

    fn greedy(element: &Element, across: bool) -> bool {
        let (sized, shared) = if across {
            ("width", "width-share")
        } else {
            ("height", "height-share")
        };
        if element.attribute(sized).is_some() || element.attribute(shared).is_some() {
            return false;
        }
        let own = if across {
            Primitive::HStack
        } else {
            Primitive::VStack
        };
        let stack = matches!(
            element.kind.primitive(),
            Some(Primitive::HStack | Primitive::VStack | Primitive::ZStack)
        );
        stack
            && element.children.iter().any(|child| {
                Self::greedy_node(child, across, element.kind.primitive() == Some(own))
            })
    }

    /// Whether a child makes its stack greedy: a spacer along the stack's own axis, or a stack
    /// that is greedy itself, looked for through a choice and a loop as well.
    fn greedy_node(node: &Node, across: bool, along_own: bool) -> bool {
        match node {
            Node::Element { element } => {
                (along_own && element.kind.primitive() == Some(Primitive::Spacer))
                    || Self::greedy(element, across)
            }
            Node::Conditional {
                branches, fallback, ..
            } => {
                branches
                    .iter()
                    .any(|branch| Self::greedy_node(&branch.body, across, along_own))
                    || fallback
                        .as_deref()
                        .is_some_and(|node| Self::greedy_node(node, across, along_own))
            }
            Node::Each { body, .. } => Self::greedy_node(body, across, along_own),
            _ => false,
        }
    }

    fn row_weight(element: &Element) -> Vec<String> {
        // A stack that is greedy across takes the room a row leaves, the way the reference
        // measures it, so what comes after it in the row is still given its own size.
        if element.attribute("width").is_none() && Self::greedy_across(element) {
            return vec![".weight(1f)".to_owned()];
        }
        let filling = element.attribute("width").or_else(|| {
            if element.kind.primitive() != Some(Primitive::Button) {
                return None;
            }
            element.children.iter().find_map(|child| match child {
                Node::Element { element: label } => label.attribute("width"),
                _ => None,
            })
        });
        match filling.and_then(|attribute| attribute.value.base()) {
            Some(Value::Width { width: Width::Fill }) => vec![".weight(1f)".to_owned()],
            Some(Value::Width {
                width: Width::FillWhen { when },
            }) => vec![format!(
                ".then(if ({}) Modifier.weight(1f) else Modifier)",
                expr::write(when)
            )],
            _ => Vec::new(),
        }
    }

    /// A fill down a column is a weight, as a fill along a row is: Compose measures a child told
    /// to fill the height before the siblings after it, and two told to fill left the second none.
    fn column_weight(element: &Element) -> Vec<String> {
        if element.attribute("height").is_none() && Self::greedy_along(element) {
            return vec![".weight(1f)".to_owned()];
        }
        match element
            .attribute("height")
            .and_then(|attribute| attribute.value.base())
        {
            Some(Value::Width { width: Width::Fill }) => vec![".weight(1f)".to_owned()],
            Some(Value::Width {
                width: Width::FillWhen { when },
            }) => vec![format!(
                ".then(if ({}) Modifier.weight(1f) else Modifier)",
                expr::write(when)
            )],
            _ => Vec::new(),
        }
    }

    fn modifier(&self, element: &Element) -> Vec<String> {
        let mut parts: Vec<String> = Vec::new();

        // Across the other axis a greedy stack needs no word: a row holding a weighted spacer
        // already takes the width it is offered, and a column holding such a row is as wide.
        if self.in_row() && !self.root {
            parts.extend(Self::row_weight(element));
        }
        if self.in_column() && !self.root {
            parts.extend(Self::column_weight(element));
        }
        // Each modifier wraps what came before it on the reference, and Compose applies one to
        // what comes after it, so the chain is the reference's read backwards: the last word
        // written is the outermost box and goes first. Written in a fixed order instead, a
        // border drawn after a padding sat inside it, a frame set before a padding left the
        // padding no room, and a turn after a ground turned only what the ground held.
        let mut groups: Vec<(u32, usize, Vec<String>)> = Vec::new();
        let mut group = |at: Option<&Attribute>, written: Vec<String>| {
            if !written.is_empty() {
                // A chain of calls shares one beginning and each call ends later than the one
                // before it, so where a modifier ends is where it stands in the chain.
                let end = at.map_or(0, |attribute| attribute.span.end);
                groups.push((end, groups.len(), written));
            }
        };
        group(element.attribute("rotation"), self.turned(element));
        group(element.attribute("scale"), self.scaled(element));
        group(
            element
                .attribute("nudge-x")
                .or(element.attribute("nudge-y")),
            self.nudged(element),
        );
        group(element.attribute("shadow"), self.shadowed(element));
        if let Some(width) = element.attribute("width") {
            group(Some(width), self.width_parts(width, element));
        }
        if let Some(height) = element.attribute("height") {
            group(Some(height), self.height_parts(height));
        }
        if let Some(aspect) = element.attribute("aspect") {
            group(
                Some(aspect),
                vec![format!(".aspectRatio({})", self.fraction(aspect))],
            );
        }
        // A share of the parent along the stack it sits in is a weight: Compose measures a row's
        // children one after another, so a fraction of the width asked second was a fraction of
        // what the first had left, and two halves came out as a half and a quarter. Across the
        // other axis a share is what it says, a fraction of the fill.
        for (name, call, along) in [
            ("width-share", "fillMaxWidth", self.in_row() && !self.root),
            (
                "height-share",
                "fillMaxHeight",
                self.in_column() && !self.root,
            ),
        ] {
            if let Some(share) = element.attribute(name) {
                // Along the stack the weight moves to its new value rather than jumping, the
                // way the browser transitions a flex and SwiftUI eases a layout. Half a second
                // is Weft's own, since a project's durations are its own to name.
                // Compose refuses a weight of nought, and a share of nought is a stretch the design
                // draws at no width (a side on no points against one on four thousand), so the
                // weight floors a hair above it: the stretch is still nothing to the eye.
                let written = if along {
                    format!(
                        ".weight(maxOf(1e-4f, animateFloatAsState({}, tween(500, easing = WeftEase.out), label = \"share\").value))",
                        self.fraction(share)
                    )
                } else {
                    format!(".{call}({})", self.fraction(share))
                };
                group(Some(share), vec![written]);
            }
        }
        for (at, written) in self.clipped(element) {
            group(Some(at), written);
        }
        if let Some(background) = element.attribute("background") {
            group(
                Some(background),
                vec![format!(".background({})", self.fill(background))],
            );
        }
        for (names, written) in self.padding_groups(element) {
            group(names, written);
        }
        group(element.attribute("border"), self.bordered(element));
        // Compose takes a fraction as a Float, and a bare number there is a Double.
        if let Some(opacity) = element.attribute("opacity") {
            group(
                Some(opacity),
                vec![format!(".alpha({})", self.fraction(opacity))],
            );
        }
        if let Some(visible) = element.attribute("visible") {
            group(
                Some(visible),
                vec![format!(".alpha(if ({}) 1f else 0f)", self.value(visible))],
            );
        }
        // Later in the source is outer in the chain. Two written at one place, or none written
        // by the author at all, keep the order above, which is the one they were read in before.
        groups.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
        for (_, _, written) in groups {
            parts.extend(written);
        }
        parts.extend(semantics(&element.a11y, &|value| self.text_value(value)));

        // A root with nothing of its own still carries the caller's modifier: a card handed a
        // ground and a clip drew bare over the screen when its own source asked for nothing.
        if parts.is_empty() && !self.root {
            Vec::new()
        } else {
            vec![modifier_argument(&parts, self.root)]
        }
    }

    /// The clips, each with the attribute it was read from: every corner at once, or one end
    /// only, which is the shape of a panel rising from an edge — the corners it meets the
    /// screen at stay square, because a corner there would show the screen through.
    fn clipped<'e>(&self, element: &'e Element) -> Vec<(&'e Attribute, Vec<String>)> {
        let mut out = Vec::new();
        if let Some(radius) = element
            .attribute("radius")
            .or(element.attribute("corner-radius"))
        {
            out.push((
                radius,
                vec![format!(
                    ".clip(RoundedCornerShape({}))",
                    self.radius(radius)
                )],
            ));
        }
        for (name, ends) in [
            ("radius-top", ["topStart", "topEnd"]),
            ("radius-bottom", ["bottomStart", "bottomEnd"]),
        ] {
            if let Some(radius) = element.attribute(name) {
                let held = self.radius(radius);
                out.push((
                    radius,
                    vec![format!(
                        ".clip(RoundedCornerShape({} = {held}, {} = {held}))",
                        ends[0], ends[1]
                    )],
                ));
            }
        }
        out
    }

    /// The paddings, each with the attribute it was read from so it can take its place in the
    /// chain: one for all sides, one for the axes, one for the sides named.
    fn padding_groups<'e>(
        &self,
        element: &'e Element,
    ) -> Vec<(Option<&'e Attribute>, Vec<String>)> {
        let mut out = Vec::new();
        if let Some(padding) = element.attribute("padding") {
            out.push((
                Some(padding),
                vec![format!(".padding({})", self.length(padding))],
            ));
        }
        let axes = [("padding-x", "horizontal"), ("padding-y", "vertical")];
        let sides = [
            ("padding-top", "top"),
            ("padding-bottom", "bottom"),
            ("padding-leading", "start"),
            ("padding-trailing", "end"),
        ];
        for names in [&axes[..], &sides[..]] {
            let written = self.padded(element, names);
            if !written.is_empty() {
                let first = names.iter().find_map(|(name, _)| element.attribute(name));
                out.push((first, vec![format!(".padding({})", written.join(", "))]));
            }
        }
        out
    }

    /// A hairline in the same shape the corners have, so a rounded card gets a rounded edge.
    fn bordered(&self, element: &Element) -> Vec<String> {
        let Some(border) = element.attribute("border") else {
            return Vec::new();
        };
        // The width is a length like any other: a choice between two numbers says its units on
        // each, because Kotlin will not add them to a conditional that mixes a whole and a half.
        let width = element
            .attribute("border-width")
            .map_or_else(|| "1.dp".to_owned(), |found| self.measured(found, "dp"));
        let shape = element
            .attribute("radius")
            .or(element.attribute("corner-radius"))
            .map_or_else(
                || "RectangleShape".to_owned(),
                |radius| format!("RoundedCornerShape({})", self.radius(radius)),
            );
        // An edge drawn in dashes is drawn rather than set, which the support file holds.
        if let Some(dash) = element.attribute("border-dash") {
            let corner = element
                .attribute("radius")
                .or(element.attribute("corner-radius"))
                .map_or_else(|| "0".to_owned(), |radius| self.value(radius));
            vec![format!(
                ".weftDashedBorder({width}, {}, {corner}, ({}).dp)",
                self.value(border),
                self.value(dash)
            )]
        } else {
            vec![format!(".border({width}, {}, {shape})", self.value(border))]
        }
    }

    /// A size worked out as a component draws, written as the length Compose takes.
    ///
    /// A design token is already a `Dp`, and so is a value declared as one; a number worked out
    /// from anything else is a count of units and has to be told so.
    /// A length that may be nothing: the arm that is a length wears its unit, the other is a
    /// length not specified, never null wearing a unit. None where neither arm is nothing.
    fn length_or_nothing(&self, value: &ir::Expr) -> Option<String> {
        let ir::Expr::Conditional {
            condition,
            then,
            otherwise,
            ..
        } = value
        else {
            return None;
        };
        let nothing = |e: &ir::Expr| matches!(e, ir::Expr::Nothing { .. });
        if !nothing(then) && !nothing(otherwise) {
            return None;
        }
        let arm = |e: &ir::Expr| {
            if nothing(e) {
                "Dp.Unspecified".to_owned()
            } else {
                self.given(e)
            }
        };
        Some(format!(
            "if ({}) {} else {}",
            expr::write(condition),
            arm(then),
            arm(otherwise)
        ))
    }

    fn given(&self, value: &ir::Expr) -> String {
        if let Some(choice) = self.length_or_nothing(value) {
            return choice;
        }
        let written = expr::write(value);
        let holds = matches!(value, ir::Expr::Token { .. })
            || matches!(value, ir::Expr::Ref { name, .. } if self.lengths.contains(name));
        if holds {
            return written;
        }
        format!("({written}).dp")
    }

    /// The size part of a modifier chain.
    fn width_parts(&self, attribute: &Attribute, element: &Element) -> Vec<String> {
        match attribute.value.base() {
            Some(Value::Width { width }) => match width {
                Width::Fit => Vec::new(),
                // Where an author says where the filled content sits, this platform says it after
                // the fill: the width is taken, and then what is in it is placed within it.
                Width::Fill => {
                    let mut out = vec![".fillMaxWidth()".to_owned()];
                    if let Some(named) = element.attribute("frame-align") {
                        let held = match self.value(named).trim_matches('"').trim_start_matches('.')
                        {
                            "leading" | "topLeading" | "bottomLeading" => "Alignment.Start",
                            "trailing" | "topTrailing" | "bottomTrailing" => "Alignment.End",
                            _ => "Alignment.CenterHorizontally",
                        };
                        out.push(format!(".wrapContentWidth({held})"));
                    }
                    out
                }
                // Compose chooses the modifier rather than the value: there is no "no maximum" to
                // hand `widthIn`, and a width that is only sometimes filled is two modifiers.
                Width::FillWhen { when } => vec![format!(
                    ".then(if ({}) Modifier.fillMaxWidth() else Modifier)",
                    expr::write(when)
                )],
                Width::Max { limit } => {
                    vec![format!(".widthIn(max = {}.dp)", number(*limit))]
                }
                Width::Fixed { value } => vec![format!(".width({}.dp)", number(*value))],
                Width::Given { value } => vec![format!(".width({})", self.given(value))],
                Width::GivenMax { value } => {
                    vec![format!(".widthIn(max = {})", self.given(value))]
                }
            },
            _ => Vec::new(),
        }
    }

    /// A fraction, as Kotlin wants it: a literal carries the `f` suffix, and anything else is a
    /// `Double` that has to be told it is a `Float`. `0.4f` is right and `sharef` is not a name.
    fn fraction(&self, attribute: &Attribute) -> String {
        let written = self.value(attribute);
        if written.parse::<f64>().is_ok() {
            format!("{written}f")
        } else {
            format!("({written}).toFloat()")
        }
    }

    /// The other axis, written the same way.
    fn height_parts(&self, attribute: &Attribute) -> Vec<String> {
        match attribute.value.base() {
            Some(Value::Width { width }) => match width {
                Width::Fit => Vec::new(),
                Width::Fill => vec![".fillMaxHeight()".to_owned()],
                Width::FillWhen { when } => vec![format!(
                    ".then(if ({}) Modifier.fillMaxHeight() else Modifier)",
                    expr::write(when)
                )],
                Width::Max { limit } => {
                    vec![format!(".heightIn(max = {}.dp)", number(*limit))]
                }
                Width::Fixed { value } => vec![format!(".height({}.dp)", number(*value))],
                Width::Given { value } => vec![format!(".height({})", self.given(value))],
                Width::GivenMax { value } => {
                    vec![format!(".heightIn(max = {})", self.given(value))]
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
                .map_or_else(|| "null".to_owned(), |value| self.one(value));
        }
        let arguments: Vec<String> = attribute
            .value
            .entries()
            .map(|(class, value)| format!("{} = {}", class.as_str(), self.one(value)))
            .collect();
        format!("weftWidth.pick({})", arguments.join(", "))
    }

    /// A fill, which Compose takes as either a colour or a brush and never as both. A fill that is
    /// a gradient on one branch and a colour on another has no common type between them, so every
    /// colour in it is read as the single-stop brush it already is.
    fn fill(&self, attribute: &Attribute) -> String {
        let mixed = attribute
            .value
            .base()
            .and_then(|value| match value {
                Value::Expr { expr } => Some(expr),
                _ => None,
            })
            .is_some_and(expr::mixes_a_fill);
        if !mixed {
            return self.value(attribute);
        }
        match attribute.value.base() {
            Some(Value::Expr { expr }) => expr::as_brush(expr),
            _ => self.value(attribute),
        }
    }

    /// One attribute's value where Kotlin wants a length. A token already names a `Dp`; a plain
    /// number written in the source is points, and Compose will not take a bare number for one.
    fn length(&self, attribute: &Attribute) -> String {
        self.measured(attribute, "dp")
    }

    /// One attribute's value in the units Kotlin states a length in. A bare number is points, and
    /// a choice between two of them is two numbers, each of which needs its units: `if (small) 6
    /// else 8` is not a length, and Compose will not take one for one.
    fn measured(&self, attribute: &Attribute, unit: &str) -> String {
        if let Some(Value::Expr { expr }) = attribute.value.base()
            && let Some(written) = self.measured_expr(expr, unit)
        {
            return written;
        }
        let written = self.value(attribute);
        // A number written in the source is points, whatever shape the attribute took to get here.
        if written.parse::<f64>().is_ok() {
            format!("{written}.{unit}")
        } else {
            written
        }
    }

    /// The same, reading into a conditional's arms and across a sum. `None` where nothing in it is
    /// a bare number.
    ///
    /// Something that is already a length keeps its own spelling and takes no units: the room a
    /// device wants at an edge is a length the platform hands over, and so is a token from the
    /// space or radius scale. Mixed with a bare number — the padding under a foot that is there or
    /// not — only the number needs saying in units, and reading the whole thing as "not a length"
    /// left that number bare beside a value that was one, which Kotlin will not add together.
    fn measured_expr(&self, expr: &Expr, unit: &str) -> Option<String> {
        match expr {
            Expr::Number { .. } | Expr::Int { .. } => Some(format!("{}.{unit}", expr::write(expr))),
            // A prop that is a bare number: the caller measured it in points, so it takes units here.
            Expr::Ref { name, .. } if self.numbers.contains(name) && expr::write(expr) == *name => {
                Some(format!("{name}.{unit}"))
            }
            // No length at all: a cap a panel does without when it does not scroll. Compose says
            // that as a length that is not specified, never as null wearing a unit.
            Expr::Nothing { .. } => Some("Dp.Unspecified".to_owned()),
            Expr::Inset { .. } => Some(expr::write(expr)),
            Expr::Token { token, .. }
                if matches!(token.kind, ir::TokenKind::Dimension | ir::TokenKind::Radius) =>
            {
                Some(expr::write(expr))
            }
            Expr::Conditional {
                condition,
                then,
                otherwise,
                ..
            } => {
                let then = self.measured_expr(then, unit)?;
                let otherwise = self.measured_expr(otherwise, unit)?;
                // Bracketed, because a choice standing in a sum otherwise swallows what follows
                // it: `if (a) x else y + z` adds z to y alone, and a foot's safe area went missing.
                Some(format!(
                    "(if ({}) {then} else {otherwise})",
                    expr::write(condition)
                ))
            }
            // A length plus a length: the padding a foot asks for on top of the room the device
            // wants. Each side says its own units, because one of them may already have them.
            Expr::Binary {
                op: op @ (ir::BinaryOp::Add | ir::BinaryOp::Subtract),
                left,
                right,
                ..
            } => {
                let left = self.measured_expr(left, unit)?;
                let right = self.measured_expr(right, unit)?;
                let said = if matches!(op, ir::BinaryOp::Add) {
                    "+"
                } else {
                    "-"
                };
                Some(format!("({left} {said} {right})"))
            }
            _ => None,
        }
    }

    /// The same, where Kotlin wants a length in text's own units: a line's height and the space
    /// between letters scale with the reader's type size, which is what `sp` means.
    fn text_length(&self, attribute: &Attribute) -> String {
        self.measured(attribute, "sp")
    }

    /// A corner radius. A bare number is points on every other platform and a percentage here,
    /// where `RoundedCornerShape(6)` is six per cent of the side: a set drawn twenty-one tall came
    /// out square-cornered. A number is written in dp; a token or an expression already is one.
    fn radius(&self, attribute: &Attribute) -> String {
        self.measured(attribute, "dp")
    }

    /// One value, whatever kind it is.
    fn one(&self, value: &Value) -> String {
        match value {
            Value::Token { token }
            | Value::Expr {
                expr: Expr::Token { token, .. },
            } => self.token(token),
            Value::Expr { expr } => expr::write(expr),
            Value::Keyword { keyword } => quoted(keyword),
            Value::Width { width } => match width {
                Width::Fit | Width::Fill | Width::FillWhen { .. } => "Dp.Unspecified".to_owned(),
                Width::Given { value } | Width::GivenMax { value } => expr::write(value),
                Width::Max { limit } | Width::Fixed { value: limit } => {
                    format!("{}.dp", number(*limit))
                }
            },
        }
    }

    /// A value where Kotlin wants text, such as a content description.
    fn text_value(&self, value: &Value) -> String {
        match value {
            // What a screen reader is told is text, so a value that may be absent falls back.
            Value::Expr { expr } if ir::draws_optional(expr, self.optionals) => {
                format!(r#"{} ?: """#, expr::write(expr))
            }
            Value::Expr { expr } => expr::write(expr),
            Value::Keyword { keyword } => quoted(keyword),
            Value::Token { token } => self.token(token),
            Value::Width { .. } => quoted(""),
        }
    }

    /// A token, read as a function of the width class when its value varies by one.
    fn token(&self, token: &ir::TokenRef) -> String {
        let name = TokenNames::qualified(token);
        if emit::varies_by_width(self.tokens, token) {
            format!("{name}(weftWidth)")
        } else {
            name
        }
    }

    /// A call with no children, wrapped where the arguments are long.
    fn call(w: &mut Writer, name: &str, arguments: &[String]) {
        Self::open(w, name, arguments, "");
    }

    /// A call that opens a trailing block, wrapped where the arguments are long.
    fn call_open(w: &mut Writer, name: &str, arguments: &[String]) {
        Self::open(w, name, arguments, " {");
    }

    /// The one place a call is written, so every call wraps at the same width.
    fn open(w: &mut Writer, name: &str, arguments: &[String], tail: &str) {
        let one_line = format!("{name}({}){tail}", arguments.join(", "));
        if one_line.chars().count() + w.depth() * 4 <= 100 {
            w.line(one_line);
            return;
        }
        w.line(format!("{name}("));
        w.indented(|w| {
            for argument in arguments {
                // One argument can be the long thing on its own — a modifier chain is one argument
                // however many links it carries — so it breaks before each of its own links rather
                // than standing as a line nothing can read.
                if argument.chars().count() + w.depth() * 4 <= WIDE_LINK {
                    w.line(format!("{argument},"));
                    continue;
                }
                let links = chain_links(argument);
                if links.len() < 2 {
                    w.line(format!("{argument},"));
                    continue;
                }
                w.line(&links[0]);
                w.indented(|w| {
                    let last = links.len() - 1;
                    for (at, link) in links.iter().enumerate().skip(1) {
                        w.line(format!("{link}{}", if at == last { "," } else { "" }));
                    }
                });
            }
        });
        w.line(format!("){tail}"));
    }
}

/// The one modifier argument, broken across lines when the chain is long.
///
/// Compose applies a modifier in the order it is written, so the order is fixed: size, then
/// padding, then background, then shape, then semantics.
fn modifier_argument(parts: &[String], root: bool) -> String {
    let base = if root { "modifier" } else { "Modifier" };
    format!("modifier = {base}{}", parts.join(""))
}

/// How wide one link of a chain may run before its own arguments are each given a line. A link
/// carrying four arguments is as unreadable as a chain of four links on one line.
const WIDE_LINK: usize = 96;

/// One link of a modifier chain, with its arguments each on a line where the link will not read on
/// one. Generated source is read like anything else in the app.
fn broken(part: &str) -> String {
    if part.chars().count() <= WIDE_LINK {
        return part.to_owned();
    }
    let Some(open) = part.find('(') else {
        return part.to_owned();
    };
    let Some(close) = part.rfind(')') else {
        return part.to_owned();
    };
    if close < open {
        return part.to_owned();
    }
    let arguments = split_arguments(&part[open + 1..close]);
    if arguments.len() < 2 {
        return part.to_owned();
    }
    // One step in from the link, and the close level with it. The writer indents every line of
    // what it is given by where it already is, so what is added here is the step and not the
    // whole depth: adding the depth here too put the arguments two steps in and the close one.
    let mut out = part[..=open].to_owned();
    for argument in &arguments {
        out.push_str("\n    ");
        out.push_str(argument);
        out.push(',');
    }
    out.push_str("\n)");
    out.push_str(&part[close + 1..]);
    out
}

/// One call, written the way every call in this emitter is written: on one line where it reads on
/// one, and one argument to a line where it does not. Reachable from the preview writer, which is
/// the only other place a call this long is written.
pub(crate) fn write_call(w: &mut Writer, name: &str, arguments: &[String]) {
    View::call(w, name, arguments);
}

/// A chain's own links: the text before its first top-level dot, then each `.link(...)` after it.
/// A dot inside brackets belongs to what is inside them, and a dot between digits is a number.
fn chain_links(value: &str) -> Vec<String> {
    let bytes = value.as_bytes();
    let mut at_dots = Vec::new();
    let mut depth = 0usize;
    for (at, c) in value.char_indices() {
        match c {
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => depth = depth.saturating_sub(1),
            '.' if depth == 0 && at > 0 && !bytes[at - 1].is_ascii_digit() => at_dots.push(at),
            _ => {}
        }
    }
    if at_dots.is_empty() {
        return Vec::new();
    }
    let mut out = vec![value[..at_dots[0]].to_owned()];
    for (at, dot) in at_dots.iter().enumerate() {
        let end = at_dots.get(at + 1).copied().unwrap_or(value.len());
        out.push(broken(&value[*dot..end]));
    }
    out
}

/// A call's arguments, split where its brackets and braces are even.
fn split_arguments(inner: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut depth = 0usize;
    let mut start = 0usize;
    for (at, c) in inner.char_indices() {
        match c {
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => depth = depth.saturating_sub(1),
            ',' if depth == 0 => {
                out.push(inner[start..at].trim().to_owned());
                start = at + 1;
            }
            _ => {}
        }
    }
    let tail = inner[start..].trim();
    if !tail.is_empty() {
        out.push(tail.to_owned());
    }
    out
}

/// The key a lazy list identifies items by.
fn key_lambda(key: &Expr, item: &str) -> String {
    match key {
        Expr::Ref { name, path, .. } if name == item && !path.is_empty() => {
            format!("{{ it.{} }}", path.join("."))
        }
        _ => "{ it }".to_owned(),
    }
}

/// The lambda a handler becomes.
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
        Action::SetState { name, value } => format!("{{ {name} = {} }}", expr::write(value)),
        Action::ToggleState { name } => format!("{{ {name} = !{name} }}"),
    }
}

/// The semantics parts an element's accessibility asks for.
///
/// A hint says what activating the element does, which `TalkBack` reads from the label on the
/// click action: "double tap to open". Dropping it would lose the one sentence a screen reader
/// user needs most.
/// A number written as Kotlin, which is the expression itself or the figure it holds.
fn truth_free(value: &Value) -> String {
    match value {
        Value::Expr { expr } => expr::write(expr),
        other => format!("{other:?}"),
    }
}

fn semantics(a11y: &Accessibility, text: &dyn Fn(&Value) -> String) -> Vec<String> {
    let mut parts = Vec::new();
    if a11y.hidden {
        parts.push(".clearAndSetSemantics {}".to_owned());
        return parts;
    }
    let mut body: Vec<String> = Vec::new();
    if let Some(label) = a11y.label.as_ref().map(text) {
        body.push(format!("contentDescription = {label}"));
    }
    if let Some(value) = a11y.value.as_ref().map(text) {
        body.push(format!("stateDescription = {value}"));
    }
    if let Some(hint) = a11y.hint.as_ref().map(text) {
        body.push(format!("onClick(label = {hint}, action = null)"));
    }
    if a11y.heading {
        body.push("heading()".to_owned());
    }
    if let Some(selected) = &a11y.selected {
        body.push(format!("selected = {}", truth(selected)));
    }
    // Where this falls in the order a reader walks the screen: higher is met first, as it is on
    // the other targets. An index is read inside a group, so the element saying one is one.
    if let Some(order) = &a11y.order {
        body.push("isTraversalGroup = true".to_owned());
        body.push(format!("traversalIndex = {}f", truth_free(order)));
    }
    let inside = if body.is_empty() {
        String::new()
    } else {
        format!(" {} ", body.join("; "))
    };
    if a11y.merge_children {
        parts.push(format!(".semantics(mergeDescendants = true) {{{inside}}}"));
    } else if !inside.is_empty() {
        parts.push(format!(".semantics {{{inside}}}"));
    }
    parts
}

/// A condition as Kotlin, which is the expression itself or the word a keyword stands for.
fn truth(value: &Value) -> String {
    match value {
        Value::Expr { expr } => expr::write(expr),
        Value::Keyword { keyword } => (keyword != "false").to_string(),
        _ => "true".to_owned(),
    }
}

/// A run of text, with interpolation, as one Kotlin string template.
fn text_literal(parts: &[TextPart], optionals: &[String], texts: &[String]) -> String {
    // A phrase is already text, so wrapping it in a template would say the same thing twice.
    if let [TextPart::Interpolation { expr }] = parts
        && ir::draws_plain_text(expr, texts)
    {
        // A value that may be absent draws as nothing rather than as "null".
        if ir::draws_optional(expr, optionals) {
            return format!(r#"{} ?: """#, expr::write(expr));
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
                        '$' => out.push_str("\\$"),
                        other => out.push(other),
                    }
                }
            }
            TextPart::Interpolation { expr } => {
                // A value that may be absent draws as nothing rather than as "null".
                if ir::draws_optional(expr, optionals) {
                    use std::fmt::Write as _;
                    let _ = write!(out, r#"${{{} ?: ""}}"#, expr::write(expr));
                } else {
                    out.push_str(&expr::interpolated(expr));
                }
            }
        }
    }
    out.push('"');
    out
}

/// The keyword an attribute was given, without quotes.
fn keyword_of(attribute: &Attribute) -> String {
    match attribute.value.base() {
        Some(Value::Keyword { keyword }) => keyword.clone(),
        _ => "center".to_owned(),
    }
}

/// A keyword-valued attribute, written with each keyword in it put through `name`. A keyword on
/// its own is one name; a choice between two is a choice between two names, which is how a weight
/// that depends on a prop reads.
fn chosen(attribute: &Attribute, name: &dyn Fn(&str) -> String) -> String {
    match attribute.value.base() {
        Some(Value::Expr { expr }) => chosen_expr(expr, name),
        Some(Value::Keyword { keyword }) => name(keyword),
        _ => name("center"),
    }
}

/// The same, reading into a conditional's arms.
fn chosen_expr(expr: &Expr, name: &dyn Fn(&str) -> String) -> String {
    match expr {
        Expr::Keyword { keyword, .. } => name(keyword),
        Expr::Conditional {
            condition,
            then,
            otherwise,
            ..
        } => format!(
            "if ({}) {} else {}",
            expr::write(condition),
            chosen_expr(then, name),
            chosen_expr(otherwise, name)
        ),
        other => expr::write(other),
    }
}

/// An expression in a number's position, where a whole number has to say it is one: Kotlin reads
/// `20` as an `Int`, and an `Int` is not a `Double`. Only the arms of a conditional are in that
/// position; its condition is a condition. `None` where nothing in it is a bare whole number.
fn as_number(expr: &Expr) -> Option<String> {
    match expr {
        Expr::Int { value, .. } => Some(format!("{value}.0")),
        Expr::Conditional {
            condition,
            then,
            otherwise,
            ..
        } => {
            let then_text = as_number(then);
            let otherwise_text = as_number(otherwise);
            if then_text.is_none() && otherwise_text.is_none() {
                return None;
            }
            Some(format!(
                "if ({}) {} else {}",
                expr::write(condition),
                then_text.unwrap_or_else(|| expr::write(then)),
                otherwise_text.unwrap_or_else(|| expr::write(otherwise)),
            ))
        }
        _ => None,
    }
}

/// The `FontWeight` member a `SwiftUI` weight name stands for.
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

/// `Compact` from the compact class, which is how Kotlin names an enum entry.
fn pascal(class: WidthClass) -> String {
    pascal_word(class.as_str())
}

/// `Center` from `center`, and `SpaceBetween` from `space-between`.
fn pascal_word(word: &str) -> String {
    emit::upper_camel(word)
}
