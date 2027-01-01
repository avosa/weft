//! The template subset: Weft primitives, registered components, and the six directives that
//! have an equivalent on all three platforms.

use diag::{Code, Diagnostic, Span};
use ir::{
    Accessibility, Attribute, Binding, Branch, Element, ElementKind, Expr, Handler, Node,
    Primitive, Responsive, TextPart, Value, Width, WidthClass,
};

use crate::expr::{self, Scope};

/// The name a slot inside `<Adaptive>` is written with, such as `#expanded`.
const ADAPTIVE: &str = "Adaptive";
/// What is drawn over the element it sits in, at that element's own size. A reserved name rather
/// than a slot, because a slot is read as a child and an overlay is not one.
const OVERLAY: &str = "Overlay";

/// A tag as the parser read it, before it becomes a node.
#[derive(Clone, Debug)]
struct Tag {
    name: String,
    attributes: Vec<Attr>,
    self_closing: bool,
    span: Span,
}

/// One attribute as written, with the kind its prefix declares.
#[derive(Clone, Debug)]
struct Attr {
    kind: AttrKind,
    name: String,
    value: Option<String>,
    span: Span,
    value_span: Span,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum AttrKind {
    /// A plain `name="value"`.
    Static,
    /// A bound `:name="expression"`.
    Bound,
    /// An `@event="handler"`.
    Event,
    /// A directive such as `v-if`.
    Directive,
    /// A slot name such as `#compact`.
    Slot,
}

/// Reads a template into a view tree.
pub struct Parser<'a> {
    text: &'a str,
    offset: u32,
    path: &'a std::path::Path,
    scope: Scope,
    diagnostics: Vec<Diagnostic>,
    /// How many `<Adaptive>` elements the parser is inside, so a slot is only allowed in one.
    adaptive: u32,
}

impl<'a> Parser<'a> {
    /// A parser over `text`, whose first byte sits at `offset` in the whole file.
    pub fn new(path: &'a std::path::Path, text: &'a str, offset: u32, scope: Scope) -> Self {
        Self {
            text,
            offset,
            path,
            scope,
            diagnostics: Vec::new(),
            adaptive: 0,
        }
    }

    /// Everything reported while reading.
    pub fn diagnostics(self) -> Vec<Diagnostic> {
        self.diagnostics
    }

    /// Read the whole template, returning its single root node.
    pub fn parse(&mut self) -> Option<Node> {
        let mut cursor = 0usize;
        let children = self.parse_children(&mut cursor, None);
        let roots: Vec<Node> = children;
        match roots.len() {
            0 => {
                self.diagnostics.push(
                    Diagnostic::error(Code::MissingTemplate)
                        .message("this template draws nothing")
                        .at(self.path, self.span(0, 0), "here")
                        .help("a component's template holds one root element"),
                );
                None
            }
            1 => roots.into_iter().next(),
            _ => {
                let span = roots
                    .iter()
                    .map(Node::span)
                    .reduce(Span::join)
                    .unwrap_or(Span::ZERO);
                Some(Node::Fragment {
                    children: roots,
                    span,
                })
            }
        }
    }

    /// Read nodes until the end of the text, or until `closing` is met.
    fn parse_children(&mut self, cursor: &mut usize, closing: Option<&str>) -> Vec<Node> {
        let mut nodes: Vec<Node> = Vec::new();
        let mut pending: Vec<(Expr, Node)> = Vec::new();

        while *cursor < self.text.len() {
            let rest = &self.text[*cursor..];
            if rest.starts_with("<!--") {
                *cursor += rest.find("-->").map_or(rest.len(), |end| end + 3);
                continue;
            }
            if let Some(after) = rest.strip_prefix("</") {
                let name: String = after
                    .chars()
                    .take_while(|c| c.is_ascii_alphanumeric() || *c == '-')
                    .collect();
                let end = rest.find('>').map_or(rest.len(), |e| e + 1);
                if closing == Some(name.as_str()) {
                    *cursor += end;
                    break;
                }
                self.diagnostics.push(
                    Diagnostic::error(Code::UnexpectedEndTag)
                        .message(format!("`</{name}>` closes nothing that is open"))
                        .at(self.path, self.span(*cursor, *cursor + end), "here"),
                );
                *cursor += end;
                continue;
            }
            if rest.starts_with('<') {
                let start = *cursor;
                let Some(tag) = self.parse_tag(cursor) else {
                    continue;
                };
                Self::flush_if_not_branch(&tag, &mut pending, &mut nodes);
                if let Some(node) = self.build(&tag, cursor, &mut pending, &mut nodes) {
                    nodes.push(node);
                }
                if *cursor <= start {
                    // A tag the parser could not advance past would loop forever.
                    *cursor = start + 1;
                }
                continue;
            }

            let end = rest.find('<').map_or(self.text.len(), |e| *cursor + e);
            let chunk = &self.text[*cursor..end];
            if let Some(text) = self.parse_text(chunk, *cursor) {
                nodes.push(text);
            }
            *cursor = end;
        }

        Self::flush(&mut pending, &mut nodes);
        nodes
    }

    /// A conditional chain ends at the first element that is not `v-else-if` or `v-else`.
    fn flush_if_not_branch(tag: &Tag, pending: &mut Vec<(Expr, Node)>, nodes: &mut Vec<Node>) {
        let continues = tag.attributes.iter().any(|a| {
            a.kind == AttrKind::Directive && matches!(a.name.as_str(), "else-if" | "else")
        });
        if !continues {
            Self::flush(pending, nodes);
        }
    }

    /// Turn a finished chain of branches into one conditional node.
    fn flush(pending: &mut Vec<(Expr, Node)>, nodes: &mut Vec<Node>) {
        if pending.is_empty() {
            return;
        }
        let branches: Vec<Branch> = pending
            .drain(..)
            .map(|(condition, body)| Branch { condition, body })
            .collect();
        let span = branches
            .iter()
            .map(|b| b.body.span())
            .reduce(Span::join)
            .unwrap_or(Span::ZERO);
        nodes.push(Node::Conditional {
            branches,
            fallback: None,
            span,
        });
    }

    /// Read one opening or self-closing tag, leaving the cursor just after it.
    fn parse_tag(&mut self, cursor: &mut usize) -> Option<Tag> {
        let start = *cursor;
        let rest = &self.text[start..];
        let Some(open_end) = Self::find_tag_end(rest) else {
            self.diagnostics.push(
                Diagnostic::error(Code::UnclosedTag)
                    .message("this tag is never closed")
                    .at(self.path, self.span(start, self.text.len()), "opened here"),
            );
            *cursor = self.text.len();
            return None;
        };
        let inside = &rest[1..open_end];
        let name: String = inside
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
            .collect();
        let self_closing = inside.trim_end().ends_with('/');
        let attribute_text = &inside[name.len()..];
        let attributes = self.parse_attributes(attribute_text, start + 1 + name.len());
        *cursor = start + open_end + 1;
        Some(Tag {
            name,
            attributes,
            self_closing,
            span: self.span(start, start + open_end + 1),
        })
    }

    /// The offset of a tag's closing angle bracket, ignoring one inside a quoted value.
    fn find_tag_end(rest: &str) -> Option<usize> {
        let mut quote: Option<char> = None;
        for (i, c) in rest.char_indices() {
            match (quote, c) {
                (Some(open), _) if c == open => quote = None,
                (None, '"' | '\'') => quote = Some(c),
                (None, '>') => return Some(i),
                _ => {}
            }
        }
        None
    }

    /// Read every attribute on a tag, classifying it by its prefix.
    fn parse_attributes(&mut self, text: &str, offset: usize) -> Vec<Attr> {
        let mut attributes = Vec::new();
        let bytes = text.as_bytes();
        let mut i = 0usize;
        while i < bytes.len() {
            let c = bytes[i] as char;
            if c.is_whitespace() || c == '/' {
                i += 1;
                continue;
            }
            let name_start = i;
            while i < bytes.len() {
                let c = bytes[i] as char;
                if c.is_whitespace() || c == '=' || c == '/' {
                    break;
                }
                i += 1;
            }
            let written = &text[name_start..i];
            if written.is_empty() {
                break;
            }
            let mut value = None;
            let mut value_span = Span::ZERO;
            while i < bytes.len() && (bytes[i] as char).is_whitespace() {
                i += 1;
            }
            if i < bytes.len() && bytes[i] == b'=' {
                i += 1;
                while i < bytes.len() && (bytes[i] as char).is_whitespace() {
                    i += 1;
                }
                if i < bytes.len() && matches!(bytes[i], b'"' | b'\'') {
                    let quote = bytes[i];
                    i += 1;
                    let value_start = i;
                    while i < bytes.len() && bytes[i] != quote {
                        i += 1;
                    }
                    value = Some(text[value_start..i].to_owned());
                    value_span = self.span(offset + value_start, offset + i);
                    i += 1;
                }
            }

            let (kind, name) = classify(written);
            attributes.push(Attr {
                kind,
                name,
                value,
                span: self.span(offset + name_start, offset + name_start + written.len()),
                value_span,
            });
        }
        attributes
    }

    /// Read a run of text, with any interpolation in place.
    fn parse_text(&mut self, chunk: &str, offset: usize) -> Option<Node> {
        let mut parts: Vec<TextPart> = Vec::new();
        let mut i = 0usize;
        while i < chunk.len() {
            if let Some(open) = chunk[i..].find("{{") {
                let literal = &chunk[i..i + open];
                if !literal.trim().is_empty() {
                    parts.push(TextPart::Literal {
                        text: collapse(literal),
                    });
                }
                let after = i + open + 2;
                let Some(close) = chunk[after..].find("}}") else {
                    self.diagnostics.push(
                        Diagnostic::error(Code::SyntaxError)
                            .message("this interpolation is never closed")
                            .at(
                                self.path,
                                self.span(offset + i + open, offset + chunk.len()),
                                "opened here",
                            )
                            .help("close it with `}}`"),
                    );
                    return None;
                };
                let source = &chunk[after..after + close];
                let span = self.span(offset + after, offset + after + close);
                match expr::lower(source, span, &self.scope, self.path) {
                    Ok(expr) => parts.push(TextPart::Interpolation { expr }),
                    Err(error) => self.diagnostics.push(error),
                }
                i = after + close + 2;
            } else {
                let literal = &chunk[i..];
                if !literal.trim().is_empty() {
                    parts.push(TextPart::Literal {
                        text: collapse(literal),
                    });
                }
                break;
            }
        }
        if parts.is_empty() {
            return None;
        }
        Some(Node::Text {
            parts,
            span: self.span(offset, offset + chunk.len()),
        })
    }

    /// Turn a tag and its children into a node, with a `v-for`'s names in scope throughout.
    ///
    /// The names a loop declares are readable by everything the element carries, so they have to
    /// be in scope before its children and its other attributes are read, not only its list.
    fn build(
        &mut self,
        tag: &Tag,
        cursor: &mut usize,
        pending: &mut Vec<(Expr, Node)>,
        nodes: &mut Vec<Node>,
    ) -> Option<Node> {
        let names = tag
            .attributes
            .iter()
            .find(|attribute| attribute.kind == AttrKind::Directive && attribute.name == "for")
            .and_then(|attribute| Self::for_names(attribute.value.as_deref().unwrap_or_default()));
        let Some((item, index)) = names else {
            return self.build_in_scope(tag, cursor, pending, nodes);
        };
        let outer = self.scope.clone();
        self.scope.bind_loop(&item, index.as_deref());
        let node = self.build_in_scope(tag, cursor, pending, nodes);
        self.scope = outer;
        node
    }

    /// Turn a tag and its children into a node, applying the directives on it.
    fn build_in_scope(
        &mut self,
        tag: &Tag,
        cursor: &mut usize,
        pending: &mut Vec<(Expr, Node)>,
        nodes: &mut Vec<Node>,
    ) -> Option<Node> {
        let adaptive = tag.name == ADAPTIVE;
        if adaptive {
            self.adaptive += 1;
        }
        let children = if tag.self_closing {
            Vec::new()
        } else {
            self.parse_children(cursor, Some(&tag.name))
        };
        if adaptive {
            self.adaptive -= 1;
        }

        if adaptive {
            return self.build_adaptive(tag, children);
        }

        let kind = self.element_kind(tag)?;
        let mut element = Element::new(kind, tag.span);
        element.children = children;
        // A `<template #overlay>` among the children is what is drawn over this, not a child of
        // it: it comes out of the list, taking the alignment written beside it.
        Self::take_overlay(&mut element);
        // A bare `<template>` outside `<Adaptive>` is Vue's own transparent wrapper, which is
        // what a group of children with no arrangement is written as. It stays a fragment rather
        // than becoming an element: an element here arranges what the component only grouped.
        let grouping = self.adaptive == 0
            && matches!(&element.kind, ElementKind::Component { name } if name == "template");

        let mut condition: Option<(String, Option<Expr>, Span)> = None;
        let mut each: Option<(String, Option<String>, Expr, Span)> = None;
        let mut key: Option<Expr> = None;

        for attribute in &tag.attributes {
            match attribute.kind {
                AttrKind::Directive => {
                    self.apply_directive(attribute, &mut element, &mut condition, &mut each);
                }
                AttrKind::Event => self.apply_event(attribute, &mut element),
                AttrKind::Static | AttrKind::Bound => {
                    self.apply_value(attribute, &mut element, &mut key);
                }
                AttrKind::Slot => {
                    // What is drawn over the element this template sits in, which is a slot here
                    // because a browser has no modifier that takes a view.
                    if attribute.name == "overlay" {
                        element.attributes.push(Attribute::uniform(
                            "overlay-slot",
                            Value::Keyword {
                                keyword: "overlay".to_owned(),
                            },
                            attribute.span,
                        ));
                        continue;
                    }
                    if self.adaptive == 0 {
                        self.diagnostics.push(
                            Diagnostic::error(Code::UnknownDirective)
                                .message(format!(
                                    "`#{}` is only used inside `<Adaptive>`",
                                    attribute.name
                                ))
                                .at(self.path, attribute.span, "here")
                                .help("name a width class inside an `<Adaptive>` element"),
                        );
                    }
                    element.attributes.push(Attribute::uniform(
                        "slot",
                        Value::Keyword {
                            keyword: attribute.name.clone(),
                        },
                        attribute.span,
                    ));
                }
            }
        }

        // A `<template #overlay>` is not a transparent group: it names what is drawn over the
        // element around it, so it stays an element long enough for that element to take it.
        let names_an_overlay = element
            .attributes
            .iter()
            .any(|attribute| attribute.name == "overlay-slot");
        let mut node = if grouping && !names_an_overlay {
            match element.children.len() {
                1 => element.children[0].clone(),
                _ => Node::Fragment {
                    children: element.children,
                    span: tag.span,
                },
            }
        } else {
            Node::element(element)
        };

        if let Some((item, index, list, span)) = each {
            let key = key.unwrap_or_else(|| Expr::bound(item.clone(), Binding::LoopItem, span));
            node = Node::Each {
                item,
                index,
                list,
                key,
                body: Box::new(node),
                span,
            };
        }

        self.apply_condition(condition, node, pending, nodes)
    }

    /// Put a node into the conditional chain its directive places it in.
    fn apply_condition(
        &mut self,
        condition: Option<(String, Option<Expr>, Span)>,
        node: Node,
        pending: &mut Vec<(Expr, Node)>,
        nodes: &mut Vec<Node>,
    ) -> Option<Node> {
        match condition {
            Some((word, Some(expr), _)) if word == "if" || word == "else-if" => {
                pending.push((expr, node));
                None
            }
            Some((word, None, span)) if word == "else" => {
                if pending.is_empty() {
                    self.diagnostics.push(
                        Diagnostic::error(Code::UnknownDirective)
                            .message("`v-else` follows nothing")
                            .at(self.path, span, "here")
                            .help("put a `v-if` on the element before this one"),
                    );
                    return Some(node);
                }
                let branches: Vec<Branch> = pending
                    .drain(..)
                    .map(|(condition, body)| Branch { condition, body })
                    .collect();
                let whole = branches
                    .iter()
                    .map(|b| b.body.span())
                    .reduce(Span::join)
                    .unwrap_or(span)
                    .join(span);
                nodes.push(Node::Conditional {
                    branches,
                    fallback: Some(Box::new(node)),
                    span: whole,
                });
                None
            }
            _ => Some(node),
        }
    }

    /// Read an `<Adaptive>` element, whose slots are named for width classes.
    fn build_adaptive(&mut self, tag: &Tag, children: Vec<Node>) -> Option<Node> {
        let mut arms: Responsive<Node> = Responsive::default();
        for child in children {
            let Node::Element { element } = &child else {
                continue;
            };
            let ElementKind::Component { name } = &element.kind else {
                continue;
            };
            if name != "template" {
                continue;
            }
            // The slot name rides on the template element as a keyword attribute.
            let Some(slot) = element
                .attribute("slot")
                .and_then(|a| match a.value.base() {
                    Some(Value::Keyword { keyword }) => Some(keyword.clone()),
                    _ => None,
                })
            else {
                continue;
            };
            match slot.parse::<WidthClass>() {
                Ok(class) => {
                    let body = if element.children.len() == 1 {
                        element.children[0].clone()
                    } else {
                        Node::Fragment {
                            children: element.children.clone(),
                            span: element.span,
                        }
                    };
                    arms.insert(class, body);
                }
                Err(error) => self.diagnostics.push(
                    Diagnostic::error(Code::UnknownWidthClass)
                        .message(error.to_string())
                        .at(self.path, element.span, "here")
                        .help("the classes are compact, medium, expanded, large and xlarge"),
                ),
            }
        }

        if arms.is_empty() {
            self.diagnostics.push(
                Diagnostic::error(Code::AdaptiveSlotEmpty)
                    .message("this `<Adaptive>` names no width class")
                    .at(self.path, tag.span, "here")
                    .help("add `<template #compact>` so the smallest width is covered"),
            );
            return None;
        }

        let by_window = tag
            .attributes
            .iter()
            .any(|a| a.name == "by-window" || a.name == "window");
        Some(Node::Adaptive {
            arms,
            by_window,
            span: tag.span,
        })
    }

    /// Lift an `<Overlay>` out of an element's children and onto the element itself: it names what
    /// is drawn over that element, which is not one of its children.
    fn take_overlay(element: &mut Element) {
        if let Some(at) = element.children.iter().position(Self::is_overlay_slot) {
            let held = element.children.remove(at);
            let held_alignment = match &held {
                Node::Element { element: slot } => {
                    slot.attribute("align")
                        .and_then(|attribute| match attribute.value.base() {
                            Some(Value::Expr {
                                expr: ir::Expr::Text { value, .. },
                            }) => Some(value.clone()),
                            Some(Value::Keyword { keyword }) => Some(keyword.clone()),
                            _ => None,
                        })
                }
                _ => None,
            };
            let body = match held {
                Node::Element { element: slot } if slot.children.len() == 1 => {
                    slot.children.into_iter().next().expect("one child")
                }
                Node::Element { element: slot } => Node::Fragment {
                    children: slot.children,
                    span: slot.span,
                },
                other => other,
            };
            let alignment = held_alignment;
            element.overlay = Some(Box::new(ir::Overlay { alignment, body }));
        }
    }

    /// Whether a child is the `<template #overlay>` that names what is drawn over its parent.
    fn is_overlay_slot(node: &Node) -> bool {
        matches!(node, Node::Element { element }
            if matches!(&element.kind, ElementKind::Component { name } if name == OVERLAY))
    }

    fn element_kind(&mut self, tag: &Tag) -> Option<ElementKind> {
        if let Some(primitive) = Primitive::from_name(&tag.name) {
            return Some(ElementKind::Primitive { primitive });
        }
        if tag.name == "template" {
            // A slot inside `<Adaptive>`: carried as a component so the arm keeps its children.
            return Some(ElementKind::Component {
                name: "template".to_owned(),
            });
        }
        if tag.name.starts_with(|c: char| c.is_ascii_lowercase()) {
            let suggestion = diag::closest(&tag.name, Primitive::ALL.iter().map(|p| p.name()));
            let mut diagnostic = Diagnostic::error(Code::RawHtmlTag)
                .message(format!("`<{}>` is not a Weft primitive", tag.name))
                .at(self.path, tag.span, "raw HTML tag");
            diagnostic = match suggestion {
                Some(name) => diagnostic.help(format!("did you mean `{name}`?")),
                None => diagnostic.help(
                    "use `VStack`, `HStack`, `ZStack`, `Text`, `Image`, `Button`, `List`, \
                     `Spacer`, `Scroll`, `Divider` or `Progress`, or register one of your own \
                     components",
                ),
            };
            self.diagnostics.push(diagnostic);
            return None;
        }
        Some(ElementKind::Component {
            name: tag.name.clone(),
        })
    }

    /// Apply one directive to the element being built.
    fn apply_directive(
        &mut self,
        attribute: &Attr,
        element: &mut Element,
        condition: &mut Option<(String, Option<Expr>, Span)>,
        each: &mut Option<(String, Option<String>, Expr, Span)>,
    ) {
        match attribute.name.as_str() {
            "if" | "else-if" | "show" => {
                let Some(expr) = self.value_expr(attribute) else {
                    return;
                };
                if attribute.name == "show" {
                    element.attributes.push(Attribute::uniform(
                        "visible",
                        Value::Expr { expr },
                        attribute.span,
                    ));
                } else {
                    *condition = Some((attribute.name.clone(), Some(expr), attribute.span));
                }
            }
            // There and not to be acted on. The browser says it on the control; the pointer rule
            // and the word for assistive technology Weft writes alongside are the same attribute
            // said twice more, so only the one is read back.
            "disabled" => {
                if let Some(expr) = self.value_expr(attribute) {
                    element.attributes.push(Attribute::uniform(
                        "disabled",
                        Value::Expr { expr },
                        attribute.span,
                    ));
                }
            }
            "else" => *condition = Some(("else".to_owned(), None, attribute.span)),
            "for" => {
                if let Some((item, index, list)) = self.parse_for(attribute) {
                    *each = Some((item, index, list, attribute.span));
                }
            }
            "bind" | "on" => self.diagnostics.push(
                Diagnostic::error(Code::UnknownDirective)
                    .message(format!("`v-{}` needs an argument", attribute.name))
                    .at(self.path, attribute.span, "here")
                    .help(format!(
                        "write `v-{}:name`, or the shorthand `{}name`",
                        attribute.name,
                        if attribute.name == "bind" { ":" } else { "@" }
                    )),
            ),
            other => {
                let allowed = ["if", "else-if", "else", "for", "show", "bind", "on"];
                let mut diagnostic = Diagnostic::error(Code::UnknownDirective)
                    .message(format!("`v-{other}` is not part of the Weft subset"))
                    .at(self.path, attribute.span, "here");
                diagnostic = match diag::closest(other, allowed) {
                    Some(name) => diagnostic.help(format!("did you mean `v-{name}`?")),
                    None => diagnostic.help(
                        "the directives are `v-if`, `v-else-if`, `v-else`, `v-for`, `v-show`, \
                         `v-bind` and `v-on`",
                    ),
                };
                self.diagnostics.push(diagnostic);
            }
        }
    }

    /// The names `item in list` or `(item, index) in list` declares.
    fn for_names(source: &str) -> Option<(String, Option<String>)> {
        let (binding, _) = source
            .split_once(" in ")
            .or_else(|| source.split_once(" of "))?;
        let binding = binding.trim();
        let (item, index) =
            if let Some(inner) = binding.strip_prefix('(').and_then(|b| b.strip_suffix(')')) {
                let mut names = inner.split(',').map(str::trim);
                let item = names.next().unwrap_or_default().to_owned();
                (item, names.next().map(ToOwned::to_owned))
            } else {
                (binding.to_owned(), None)
            };
        Some((item, index))
    }

    /// Read `item in list` or `(item, index) in list`.
    fn parse_for(&mut self, attribute: &Attr) -> Option<(String, Option<String>, Expr)> {
        let source = attribute.value.as_deref().unwrap_or_default();
        let (_, list) = source
            .split_once(" in ")
            .or_else(|| source.split_once(" of "))?;
        let (item, index) = Self::for_names(source)?;
        if item.is_empty() {
            self.diagnostics.push(
                Diagnostic::error(Code::UnsupportedExpression)
                    .message("`v-for` needs a name for each item")
                    .at(self.path, attribute.span, "here")
                    .help("write `v-for=\"post in posts\"`"),
            );
            return None;
        }
        let list = match expr::lower(list.trim(), attribute.value_span, &self.scope, self.path) {
            Ok(expr) => expr,
            Err(error) => {
                self.diagnostics.push(error);
                return None;
            }
        };
        // `(_, at) in places` counts rather than walking: a template counts a number from one and
        // Weft counts positions from nothing, so the position is the item and the number itself
        // is thrown away. The list is the run of numbers it stands for.
        if item == "_"
            && let Some(index) = index.clone()
        {
            let span = attribute.value_span;
            // The position is now the item, so the scope must bind it as one: a key written on
            // the element reads the item it keys, not an index beside it.
            self.scope.bind(&index, Binding::LoopItem);
            return Some((
                index,
                None,
                Expr::Range {
                    start: Box::new(Expr::Int { value: 0, span }),
                    end: Box::new(list),
                    span,
                },
            ));
        }
        Some((item, index, list))
    }

    /// Apply an `@event` handler.
    fn apply_event(&mut self, attribute: &Attr, element: &mut Element) {
        let source = attribute.value.as_deref().unwrap_or_default();
        match expr::lower_action(source, attribute.value_span, &self.scope, self.path) {
            Ok(action) => element.handlers.push(Handler {
                event: attribute.name.clone(),
                action,
                span: attribute.span,
            }),
            Err(error) => self.diagnostics.push(error),
        }
    }

    /// Apply a plain or bound attribute, including the accessibility and width spellings.
    fn apply_value(&mut self, attribute: &Attr, element: &mut Element, key: &mut Option<Expr>) {
        let name = attribute.name.as_str();
        if let Some(rest) = name.strip_prefix("a11y-") {
            self.apply_accessibility(rest, attribute, &mut element.a11y);
            return;
        }
        if matches!(name, "width" | "max-width" | "height" | "max-height") {
            if let Some(width) = self.parse_width(attribute) {
                let axis = if name.ends_with("height") {
                    "height"
                } else {
                    "width"
                };
                element.attributes.push(Attribute::uniform(
                    axis,
                    Value::Width { width },
                    attribute.span,
                ));
            }
            return;
        }
        if name == "key" {
            // The key belongs to the loop around the element, not to the element itself.
            if let Some(expr) = self.value_expr(attribute) {
                *key = Some(expr);
            }
            return;
        }

        // A picture's source is text, not a name from a fixed set: `name="star"` is the asset
        // called star, and every language reads it as the text of its name.
        let is_source = element.kind.primitive().is_some() && matches!(name, "url" | "name");
        let value = match attribute.kind {
            AttrKind::Static if is_source => Responsive::uniform(Value::Expr {
                expr: Expr::Text {
                    value: attribute.value.clone().unwrap_or_default(),
                    span: attribute.value_span,
                },
            }),
            AttrKind::Static => Responsive::uniform(Value::Keyword {
                keyword: attribute.value.clone().unwrap_or_default(),
            }),
            _ => match self.responsive_value(attribute) {
                Some(value) => value,
                None => return,
            },
        };
        // In a position that takes a name from a fixed set, a bound string is that name rather
        // than a run of text: `:weight="quiet ? 'regular' : 'semibold'"` is a choice between two
        // weights, which is what the natives write it as.
        let value = if NAMED.contains(&name) {
            value.map(named_value)
        } else {
            value
        };
        element.attributes.push(Attribute {
            name: name.to_owned(),
            value,
            span: attribute.span,
        });
    }

    /// Read a bound value, which may be one value or one per width class.
    fn responsive_value(&mut self, attribute: &Attr) -> Option<Responsive<Value>> {
        let source = attribute.value.as_deref().unwrap_or_default().trim();
        if let Some(classes) = expr::responsive_object(source) {
            let mut responsive: Responsive<Value> = Responsive::default();
            for (class, inner, offset) in classes {
                let class = match class.parse::<WidthClass>() {
                    Ok(class) => class,
                    Err(error) => {
                        self.diagnostics.push(
                            Diagnostic::error(Code::UnknownWidthClass)
                                .message(error.to_string())
                                .at(self.path, attribute.value_span, "here")
                                .help(
                                    "the classes are compact, medium, expanded, large and xlarge",
                                ),
                        );
                        continue;
                    }
                };
                let span = Span::new(
                    attribute.value_span.start + as_u32(offset),
                    attribute.value_span.start + as_u32(offset + inner.len()),
                );
                match expr::lower(&inner, span, &self.scope, self.path) {
                    Ok(expr) => {
                        responsive.insert(class, value_of(expr));
                    }
                    Err(error) => self.diagnostics.push(error),
                }
            }
            return (!responsive.is_empty()).then_some(responsive);
        }
        let expr = self.value_expr(attribute)?;
        Some(Responsive::uniform(value_of(expr)))
    }

    /// Read a width, which is `fit`, `fill`, `max(...)` or `fixed(...)`.
    fn parse_width(&mut self, attribute: &Attr) -> Option<Width> {
        let source = attribute
            .value
            .as_deref()
            .unwrap_or_default()
            .trim()
            .to_owned();
        let width = match source.as_str() {
            "fit" => Width::Fit,
            "fill" => Width::Fill,
            other => {
                let number = |inner: &str| inner.trim().parse::<f64>().ok();
                if let Some(inner) = other.strip_prefix("max(").and_then(|s| s.strip_suffix(')')) {
                    Width::Max {
                        limit: number(inner)?,
                    }
                } else if let Some(inner) = other
                    .strip_prefix("fixed(")
                    .and_then(|s| s.strip_suffix(')'))
                {
                    Width::Fixed {
                        value: number(inner)?,
                    }
                } else if let Some(value) = number(other) {
                    Width::Fixed { value }
                } else if let Some(inner) = other
                    .strip_prefix("given(")
                    .and_then(|s| s.strip_suffix(')'))
                {
                    // Worked out as the page draws, so what is written is read as an expression.
                    match expr::lower(inner, attribute.value_span, &self.scope, self.path) {
                        Ok(value) => Width::Given {
                            value: Box::new(value),
                        },
                        Err(problem) => {
                            self.diagnostics.push(problem);
                            return None;
                        }
                    }
                } else if let Some(inner) = other
                    .strip_prefix("givenMax(")
                    .and_then(|s| s.strip_suffix(')'))
                {
                    // A limit worked out as the page draws: a panel that may take two thirds of
                    // the screen knows that number only once the screen is there.
                    match expr::lower(inner, attribute.value_span, &self.scope, self.path) {
                        Ok(value) => Width::GivenMax {
                            value: Box::new(value),
                        },
                        Err(problem) => {
                            self.diagnostics.push(problem);
                            return None;
                        }
                    }
                } else if let Some(inner) = other
                    .strip_prefix("fillWhen(")
                    .and_then(|s| s.strip_suffix(')'))
                {
                    // Fills where the condition holds, and takes the width of what is inside it
                    // where it does not: one width, said with a condition.
                    match expr::lower(inner, attribute.value_span, &self.scope, self.path) {
                        Ok(when) => Width::FillWhen {
                            when: Box::new(when),
                        },
                        Err(problem) => {
                            self.diagnostics.push(problem);
                            return None;
                        }
                    }
                } else {
                    self.diagnostics.push(
                        Diagnostic::error(Code::UnsupportedExpression)
                            .message(format!("`{other}` is not a width"))
                            .at(self.path, attribute.value_span, "here")
                            .help(
                                "a width is `fit`, `fill`, `fillWhen(even)`, `max(600)`, `givenMax(x)`, \
                                 `fixed(44)` or `given(tall)`",
                            ),
                    );
                    return None;
                }
            }
        };
        Some(width)
    }

    /// Apply one accessibility attribute.
    fn apply_accessibility(&mut self, rest: &str, attribute: &Attr, a11y: &mut Accessibility) {
        match rest {
            "label" | "hint" | "value" => {
                let value = match attribute.kind {
                    AttrKind::Static => Value::Expr {
                        expr: Expr::Text {
                            value: attribute.value.clone().unwrap_or_default(),
                            span: attribute.value_span,
                        },
                    },
                    _ => match self.value_expr(attribute) {
                        Some(expr) => Value::Expr { expr },
                        None => return,
                    },
                };
                match rest {
                    "label" => a11y.label = Some(value),
                    "value" => a11y.value = Some(value),
                    _ => a11y.hint = Some(value),
                }
            }
            "hidden" => a11y.hidden = attribute.value.as_deref() != Some("false"),
            "merge" | "merge-children" => {
                a11y.merge_children = attribute.value.as_deref() != Some("false");
            }
            "heading" => a11y.heading = attribute.value.as_deref() != Some("false"),
            // Where this falls in the order a reader walks the screen.
            "order" => {
                if let Some(expr) = match attribute.kind {
                    AttrKind::Static => attribute
                        .value
                        .as_deref()
                        .and_then(|said| said.trim().parse::<f64>().ok())
                        .map(|value| Expr::Number {
                            value,
                            span: attribute.value_span,
                        }),
                    _ => self.value_expr(attribute),
                } {
                    a11y.order = Some(Value::Expr { expr });
                }
            }
            "selected" => {
                a11y.selected = Some(match attribute.kind {
                    AttrKind::Static => Value::Expr {
                        expr: Expr::Bool {
                            value: attribute.value.as_deref() != Some("false"),
                            span: attribute.value_span,
                        },
                    },
                    _ => match self.value_expr(attribute) {
                        Some(expr) => Value::Expr { expr },
                        None => return,
                    },
                });
            }
            other => self.diagnostics.push(
                Diagnostic::error(Code::UnknownDirective)
                    .message(format!("`a11y-{other}` is not an accessibility attribute"))
                    .at(self.path, attribute.span, "here")
                    .help("the attributes are `a11y-label`, `a11y-hint`, `a11y-value`, `a11y-hidden`, \
                      `a11y-merge`, `a11y-heading`, `a11y-selected` and `a11y-order`"),
            ),
        }
    }

    /// Lower an attribute's value as an expression, reporting anything outside the subset.
    fn value_expr(&mut self, attribute: &Attr) -> Option<Expr> {
        let source = attribute.value.as_deref().unwrap_or_default();
        match expr::lower(source, attribute.value_span, &self.scope, self.path) {
            Ok(expr) => Some(expr),
            Err(error) => {
                self.diagnostics.push(error);
                None
            }
        }
    }

    /// A span in the whole file, from offsets inside the template body.
    fn span(&self, start: usize, end: usize) -> Span {
        Span::new(self.offset + as_u32(start), self.offset + as_u32(end))
    }
}

/// A token expression becomes a token value, so an emitter never re-reads it.
fn value_of(expr: Expr) -> Value {
    match expr {
        Expr::Token { token, .. } => Value::Token { token },
        other => Value::Expr { expr: other },
    }
}

/// The kind an attribute's prefix declares, and its name with the prefix removed.
fn classify(written: &str) -> (AttrKind, String) {
    if let Some(rest) = written.strip_prefix("v-") {
        let (name, _) = rest.split_once(':').unwrap_or((rest, ""));
        let argument = rest.split_once(':').map(|(_, a)| a).unwrap_or_default();
        return match (name, argument) {
            ("bind", argument) if !argument.is_empty() => (AttrKind::Bound, argument.to_owned()),
            ("on", argument) if !argument.is_empty() => (AttrKind::Event, argument.to_owned()),
            _ => (AttrKind::Directive, name.to_owned()),
        };
    }
    if let Some(rest) = written.strip_prefix(':') {
        return (AttrKind::Bound, rest.to_owned());
    }
    if let Some(rest) = written.strip_prefix('@') {
        return (AttrKind::Event, rest.to_owned());
    }
    if let Some(rest) = written.strip_prefix('#') {
        return (AttrKind::Slot, rest.to_owned());
    }
    (AttrKind::Static, written.to_owned())
}

/// Whitespace in a template is layout, not content: a run of it is one space.
fn collapse(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut space = false;
    for c in text.chars() {
        if c.is_whitespace() {
            space = true;
            continue;
        }
        if space && !out.is_empty() {
            out.push(' ');
        }
        space = false;
        out.push(c);
    }
    if space && !out.is_empty() {
        out.push(' ');
    }
    out
}

fn as_u32(value: usize) -> u32 {
    u32::try_from(value).unwrap_or(u32::MAX)
}

/// The attributes whose value is a name from a fixed set rather than a run of text.
const NAMED: &[&str] = &["weight", "align", "fit", "axis", "tone", "anchor"];

/// One value in a named position, with every string in it read as a name.
fn named_value(value: Value) -> Value {
    match value {
        Value::Expr { expr } => Value::Expr {
            expr: named_expr(expr),
        },
        other => other,
    }
}

/// The same, reading into a conditional's arms.
fn named_expr(expr: Expr) -> Expr {
    match expr {
        Expr::Text { value, span } => Expr::Keyword {
            keyword: value,
            span,
        },
        Expr::Conditional {
            condition,
            then,
            otherwise,
            span,
        } => Expr::Conditional {
            condition,
            then: Box::new(named_expr(*then)),
            otherwise: Box::new(named_expr(*otherwise)),
            span,
        },
        other => other,
    }
}
