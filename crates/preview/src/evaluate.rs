//! Checked IR and a set of values, resolved into a scene.
//!
//! Every branch is taken, every loop is expanded, every token is looked up for one width and one
//! appearance, and every interpolation is filled. What is left is what the component says for that
//! moment — and, beside it, every place the preview had nothing to say and did not invent one.
//!
//! Nothing here parses anything. The component arrives already read and already checked, by the
//! one compiler, and this walks it.

use std::collections::BTreeMap;

use ir::{Attribute, Element, Expr, Node, Primitive, TextPart, Value};
use tokens::{TokenSet, TokenValue};

use crate::given::{Fixture, Given};
use crate::scene::{
    Colour, Edges, Measure, Owner, Piece, PieceId, PieceKind, Scene, Semantics, Style, TypeStyle,
    Unknown, Viewport, Way,
};

/// What the evaluation is drawn against: the tokens, the adapters, and the values.
pub struct Against<'a> {
    /// The design tokens, for the width and appearance in the viewport.
    pub tokens: &'a TokenSet,
    /// Which component names the application draws itself.
    pub adapters: &'a pass::Adapters,
    /// Other Weft components, so one calling another is drawn through rather than stopped at.
    pub siblings: &'a [ir::Component],
    /// The values the component is given.
    pub fixture: &'a Fixture,
    /// The room it was given.
    pub viewport: Viewport,
    /// Where in a turn the component is caught: nothing for a component at rest, which is what a
    /// reader who asked for less movement is given, and a share of one turn otherwise.
    pub moment: Option<f64>,
}

/// One component, resolved for one set of values at one width in one appearance.
///
/// A component whose whole body sits behind a condition the values do not satisfy resolves to a
/// scene with no root, which is a true answer about that moment rather than a failure.
#[must_use]
pub fn resolve(component: &ir::Component, against: &Against<'_>) -> Scene {
    let mut hand = Hand {
        against,
        unknowns: Vec::new(),
        scope: BTreeMap::new(),
        depth: 0,
    };
    // What the component declared, so a name a fixture never filled is an unknown against the
    // name rather than a silent absence.
    for prop in &component.props {
        if let Some(value) = against.fixture.get(&prop.name) {
            hand.scope.insert(prop.name.clone(), value.clone());
        }
    }
    hand.derive(component);
    let root = hand.node(&component.body, &PieceId::root());
    Scene {
        component: component.name.clone(),
        viewport: against.viewport,
        root,
        unknowns: hand.unknowns,
    }
}

/// How deep one component may draw another before the preview stops following.
///
/// A component that calls itself is a mistake the compiler cannot always see, and a preview that
/// followed it would hang rather than report. The limit is said here so a report can name it.
const DEEPEST: usize = 24;

struct Hand<'a> {
    against: &'a Against<'a>,
    unknowns: Vec<Unknown>,
    scope: BTreeMap<String, Given>,
    depth: usize,
}

impl Hand<'_> {
    /// One node, resolved into the piece it draws, where it draws anything.
    fn node(&mut self, node: &Node, id: &PieceId) -> Option<Piece> {
        match node {
            Node::Element { element } => Some(self.element(element, id)),
            Node::Text { parts, span } => Some(Piece {
                id: id.clone(),
                kind: PieceKind::Words {
                    said: self.words(parts, id, *span),
                },
                owner: Owner::Weft,
                style: Style::default(),
                says: Semantics::default(),
                at: *span,
                children: Vec::new(),
                over: 0,
            }),
            Node::Conditional {
                branches,
                fallback,
                span,
            } => {
                for branch in branches {
                    match self.truth(&branch.condition) {
                        Some(true) => return self.node(&branch.body, id),
                        Some(false) => {}
                        None => {
                            self.unknown(
                                id,
                                "a condition reads a value nothing was given for",
                                *span,
                            );
                            return None;
                        }
                    }
                }
                fallback.as_ref().and_then(|body| self.node(body, id))
            }
            Node::Each {
                item,
                index,
                list,
                body,
                span,
                ..
            } => self.each(item, index.as_deref(), list, body, id, *span),
            Node::Adaptive { arms, span, .. } => {
                // The arrangement written for this width, or the nearest narrower one that was
                // written: a component that says nothing for a wide screen draws what it says for
                // a phone rather than nothing at all.
                if let Some(body) = arms.at(self.against.viewport.class) {
                    return self.node(body, id);
                }
                self.unknown(id, "no arrangement is written for this width", *span);
                None
            }
            Node::Fragment { children, span } => {
                // A run of siblings with no box of its own reads as a column, which is what every
                // target's own fragment does with them.
                let drawn = self.children(children, id);
                if drawn.is_empty() {
                    return None;
                }
                Some(Piece {
                    id: id.clone(),
                    kind: PieceKind::Stack { way: Way::Down },
                    owner: Owner::Weft,
                    style: Style::default(),
                    says: Semantics::default(),
                    at: *span,
                    children: drawn,
                    over: 0,
                })
            }
        }
    }

    /// Each item of a list, drawn in turn.
    fn each(
        &mut self,
        item: &str,
        index: Option<&str>,
        list: &Expr,
        body: &Node,
        id: &PieceId,
        span: diag::Span,
    ) -> Option<Piece> {
        let Some(items) = self.read(list).and_then(|held| match held {
            Given::List(items) => Some(items),
            _ => None,
        }) else {
            self.unknown(id, "a loop reads a list nothing was given for", span);
            return None;
        };
        let held_item = self.scope.get(item).cloned();
        let held_index = index.and_then(|name| self.scope.get(name).cloned());
        let mut drawn = Vec::new();
        for (at, one) in items.iter().enumerate() {
            self.scope.insert(item.to_owned(), one.clone());
            if let Some(name) = index {
                #[expect(
                    clippy::cast_possible_wrap,
                    reason = "a list a component draws is far smaller than a signed count"
                )]
                self.scope.insert(name.to_owned(), Given::Whole(at as i64));
            }
            if let Some(piece) = self.node(body, &id.child(drawn.len())) {
                drawn.push(piece);
            }
        }
        // The loop's own names leave with it, so a name outside it reads what it read before.
        restore(&mut self.scope, item, held_item);
        if let Some(name) = index {
            restore(&mut self.scope, name, held_index);
        }
        if drawn.is_empty() {
            return None;
        }
        Some(Piece {
            id: id.clone(),
            kind: PieceKind::Stack { way: Way::Down },
            owner: Owner::Weft,
            style: Style::default(),
            says: Semantics::default(),
            at: span,
            children: drawn,
            over: 0,
        })
    }

    /// One element, resolved with its style, its semantics and everything inside it.
    fn element(&mut self, element: &Element, id: &PieceId) -> Piece {
        let span = element.span;
        let name = element.kind.name();
        let owner = self.owner(element);
        // Another Weft component is drawn through: what it draws is what stands here, under
        // whatever the caller said about where it sits. Taking only the shape of its root threw
        // away its own size and ground, so a component made of one sized box measured as nothing.
        if element.kind.primitive().is_none()
            && matches!(owner, Owner::Weft)
            && let Some(mut drawn) = self.shared(element, id)
        {
            drawn.style = over(self.style(element, id), drawn.style);
            drawn.at = span;
            return drawn;
        }
        let mut kind = self.kind(element, id);
        // What a line of text holds is the line itself rather than a piece inside it: one piece
        // per drawn thing, so a comparison counting pieces counts what a reader can see.
        if let PieceKind::Words { said } = &mut kind {
            let mut held = String::new();
            for node in &element.children {
                if let Node::Text { parts, span } = node {
                    held.push_str(&self.words(parts, id, *span));
                }
            }
            if !held.is_empty() {
                *said = held;
            }
            let inside: Vec<Node> = element
                .children
                .iter()
                .filter(|node| !matches!(node, Node::Text { .. }))
                .cloned()
                .collect();
            let children = self.children(&inside, id);
            return Piece {
                id: id.clone(),
                kind,
                owner,
                style: self.style(element, id),
                says: self.semantics(element, id),
                at: span,
                children,
                over: 0,
            };
        }
        let mut children = self.children(&element.children, id);
        // What is drawn over something takes that thing's own size and adds nothing to it. They
        // are the last children, and how many there are is said, so the solver measures the rest
        // and lays these over what they settled on.
        let laid = children.len();
        for (at, over) in element.overlay.iter().enumerate() {
            if let Some(piece) = self.node(&over.body, &id.child(laid + at)) {
                children.push(piece);
            }
        }
        let over = children.len() - laid;
        if matches!(owner, Owner::App) {
            // An adapter's insides are the application's. Saying nothing about them is the whole
            // point: a preview that drew a guess at somebody else's component would be comparing
            // its own guess against the app and calling the difference a fault.
            self.unknown(
                id,
                &format!(
                    "`{name}` is drawn by the application, so what it looks like is not known here"
                ),
                span,
            );
        }
        Piece {
            id: id.clone(),
            kind,
            owner,
            style: self.style(element, id),
            says: self.semantics(element, id),
            at: span,
            children,
            over,
        }
    }

    /// What a component works out for itself: the value a piece of state starts at, and every
    /// derived value, in the order they were written. A condition reading a derived value read
    /// nothing at all before this, so a card choosing between two shapes drew neither.
    fn derive(&mut self, component: &ir::Component) {
        for state in &component.state {
            // A piece of state the caller drove is what it was driven to; everything derived from
            // it follows, which is what makes a moment of a component a moment and not a guess.
            if let Some(value) = self.against.fixture.get(&state.name) {
                self.scope.insert(state.name.clone(), value.clone());
                continue;
            }
            if let Some(value) = self.read(&state.initial) {
                self.scope.insert(state.name.clone(), value);
            }
        }
        for computed in &component.computed {
            if let Some(value) = self.read(&computed.expr) {
                self.scope.insert(computed.name.clone(), value);
            }
        }
    }

    /// Every child of an element, each with its own place in the tree.
    fn children(&mut self, nodes: &[Node], id: &PieceId) -> Vec<Piece> {
        let mut out = Vec::new();
        for node in nodes {
            // A loop's items are children of whatever holds the loop, on every target: a row of
            // them runs along the row. Drawn as a stack of their own they ran down it, so three
            // pips five points tall measured fifteen and a row of bars measured a column.
            if matches!(node, Node::Each { .. }) {
                let items = self.each_pieces(node, id, out.len());
                out.extend(items);
                continue;
            }
            if let Some(piece) = self.node(node, &id.child(out.len())) {
                out.push(piece);
            }
        }
        out
    }

    /// Every item a loop draws, each one a child of whatever holds the loop, numbered on from
    /// what is already there.
    fn each_pieces(&mut self, held: &Node, id: &PieceId, from: usize) -> Vec<Piece> {
        let Node::Each {
            item,
            index,
            list,
            body,
            span,
            ..
        } = held
        else {
            return Vec::new();
        };
        let (item, index, span) = (item.as_str(), index.as_deref(), *span);
        let Some(items) = self.read(list).and_then(|held| match held {
            Given::List(items) => Some(items),
            _ => None,
        }) else {
            self.unknown(id, "a loop reads a list nothing was given for", span);
            return Vec::new();
        };
        let held_item = self.scope.get(item).cloned();
        let held_index = index.and_then(|name| self.scope.get(name).cloned());
        let mut drawn = Vec::new();
        for (at, one) in items.iter().enumerate() {
            self.scope.insert(item.to_owned(), one.clone());
            if let Some(name) = index {
                #[expect(
                    clippy::cast_possible_wrap,
                    reason = "a list a component draws is far smaller than a signed count"
                )]
                self.scope.insert(name.to_owned(), Given::Whole(at as i64));
            }
            if let Some(piece) = self.node(body, &id.child(from + drawn.len())) {
                drawn.push(piece);
            }
        }
        // The loop's own names leave with it, so a name outside it reads what it read before.
        restore(&mut self.scope, item, held_item);
        if let Some(name) = index {
            restore(&mut self.scope, name, held_index);
        }
        drawn
    }

    /// Who owns what an element draws.
    fn owner(&self, element: &Element) -> Owner {
        match element.kind.primitive() {
            Some(Primitive::Slot) => Owner::Caller,
            Some(_) => Owner::Weft,
            None => {
                let name = element.kind.name();
                if self.against.adapters.get(name).is_some() {
                    Owner::App
                } else {
                    Owner::Weft
                }
            }
        }
    }

    /// What an element is, in the scene's own words.
    fn kind(&mut self, element: &Element, id: &PieceId) -> PieceKind {
        let name = element.kind.name();
        let Some(primitive) = element.kind.primitive() else {
            if self.against.adapters.get(name).is_some() {
                return PieceKind::Adapted {
                    called: name.to_owned(),
                };
            }
            // Another Weft component this build does not hold: named, so a scene says where the
            // hole is rather than drawing a guess.
            return PieceKind::Shared {
                called: name.to_owned(),
            };
        };
        match primitive {
            Primitive::VStack | Primitive::List => PieceKind::Stack { way: Way::Down },
            Primitive::HStack | Primitive::Grid => PieceKind::Stack { way: Way::Across },
            Primitive::ZStack => PieceKind::Stack { way: Way::Over },
            Primitive::Flow => PieceKind::Stack { way: Way::Wrap },
            Primitive::Text => PieceKind::Words {
                said: String::new(),
            },
            Primitive::Image => PieceKind::Picture {
                from: element
                    .attribute("url")
                    .and_then(|url| self.text_of(url, id)),
            },
            Primitive::Button => PieceKind::Control,
            Primitive::Divider => PieceKind::Rule,
            Primitive::Progress => PieceKind::Mark,
            Primitive::Spacer => PieceKind::Room,
            Primitive::Scroll => PieceKind::Scroll {
                way: Self::scroll_way(element),
            },
            Primitive::Slot => PieceKind::Slot {
                called: element
                    .attribute("slot")
                    .and_then(|slot| self.text_of(slot, id)),
            },
        }
    }

    /// Another Weft component drawn in place, where this build has it to hand.
    fn shared(&mut self, element: &Element, id: &PieceId) -> Option<Piece> {
        if self.depth >= DEEPEST {
            self.unknown(
                id,
                "a component draws itself deeper than a preview will follow",
                element.span,
            );
            return None;
        }
        let name = element.kind.name();
        let found = self
            .against
            .siblings
            .iter()
            .find(|sibling| sibling.name == name)?;
        // What the caller hands over becomes what the called component was given. An argument the
        // caller could not resolve is left out rather than filled, so the called component's own
        // unknown says which of its properties went unanswered.
        let mut handed = Fixture::new();
        for attribute in &element.attributes {
            if let Some(value) = self.value_as_given(attribute, id) {
                handed = handed.with(attribute.name.clone(), value);
            }
        }
        let held = std::mem::take(&mut self.scope);
        for prop in &found.props {
            if let Some(value) = handed.get(&prop.name) {
                self.scope.insert(prop.name.clone(), value.clone());
            }
        }
        self.derive(found);
        self.depth += 1;
        let drawn = self.node(&found.body, id);
        self.depth -= 1;
        self.scope = held;
        drawn
    }

    /// Which way a scrolling region runs.
    fn scroll_way(element: &Element) -> Way {
        let said = element
            .attribute("axis")
            .and_then(|axis| axis.value.base())
            .map(|value| format!("{value:?}").to_lowercase())
            .unwrap_or_default();
        match (said.contains("horizontal"), said.contains("vertical")) {
            (true, true) => Way::Both,
            (true, false) => Way::Across,
            _ => Way::Down,
        }
    }

    /// What an element is drawn in, with every token looked up for this width and appearance.
    fn style(&mut self, element: &Element, id: &PieceId) -> Style {
        let mut style = Style::default();
        for attribute in &element.attributes {
            match attribute.name.as_str() {
                "spacing" => style.gap = self.length_of(attribute, id),
                "padding" => {
                    style.padding = self.length_of(attribute, id).map(Edges::all);
                }
                "padding-top" | "padding-bottom" | "padding-leading" | "padding-trailing"
                | "padding-x" | "padding-y" => {
                    let edges = style.padding.get_or_insert_with(Edges::default);
                    if let Some(space) = self.length_of(attribute, id) {
                        side(edges, &attribute.name, space);
                    }
                }
                "background" => style.ground = self.colour_of(attribute, id),
                "foreground" => style.ink = self.colour_of(attribute, id),
                "corner" => style.corner = self.length_of(attribute, id),
                "width" => style.width = self.measure_of(attribute, id),
                "height" => style.height = self.measure_of(attribute, id),
                "type" => style.type_style = self.type_of(attribute, id),
                "opacity" => style.opacity = self.number_of(attribute, id),
                // How wide against how tall, which sizes the other way round from whichever one
                // the layout settles first.
                "aspect" => style.aspect = self.number_of(attribute, id),
                _ => {}
            }
        }
        // A weight said on its own still belongs to the style, so a type token's weight is the one
        // the component overrode rather than the one the scale carries.
        if let Some(weight) = element
            .attribute("weight")
            .and_then(|attribute| self.weight_of(attribute))
            && let Some(set) = style.type_style.as_mut()
        {
            set.weight = weight;
        }
        // Space said after a size is space around it. Every target applies what was written in
        // the order it was written, so a box framed and then padded is the frame plus the
        // padding: read as the other way round a pull's three dots measured half their height.
        let ends = |names: &[&str]| {
            element
                .attributes
                .iter()
                .filter(|attribute| names.iter().any(|name| attribute.name.starts_with(name)))
                .map(|attribute| attribute.span.end)
                .max()
        };
        if let (Some(padded), Some(sized)) = (ends(&["padding"]), ends(&["width", "height"])) {
            style.padding_outside = padded > sized;
        }

        // A rule is drawn in the separator token and a waiting mark in the ink, on every target,
        // so the scene carries the same colour the emitters write.
        let drawn_in = match element.kind.primitive() {
            Some(Primitive::Divider) => Some("separator"),
            Some(Primitive::Progress) if style.ink.is_none() => Some("ink"),
            _ => None,
        };
        if let Some(name) = drawn_in
            && let Some(TokenValue::Color { color }) =
                self.token(&ir::TokenRef::new(ir::TokenKind::Color, name))
        {
            style.ink = Some(Colour::new(color.red, color.green, color.blue, color.alpha));
        }
        style
    }

    /// What an element tells assistive technology.
    fn semantics(&mut self, element: &Element, id: &PieceId) -> Semantics {
        let say = |hand: &mut Self, value: &Option<Value>| -> Option<String> {
            value
                .as_ref()
                .and_then(|value| hand.text_of_value(value, id))
        };
        Semantics {
            label: say(self, &element.a11y.label),
            role: None,
            value: say(self, &element.a11y.value),
            hidden: element.a11y.hidden,
            disabled: element
                .attribute("disabled")
                .and_then(|attribute| self.bool_of(attribute))
                .unwrap_or(false),
        }
    }

    /// Words, with every interpolation filled.
    fn words(&mut self, parts: &[TextPart], id: &PieceId, span: diag::Span) -> String {
        let mut said = String::new();
        for part in parts {
            match part {
                TextPart::Literal { text, .. } => said.push_str(text),
                TextPart::Interpolation { expr, .. } => match self.read(expr) {
                    Some(value) => said.push_str(&written(&value)),
                    None => {
                        self.unknown(id, "a line reads a value nothing was given for", span);
                    }
                },
            }
        }
        said
    }

    /// Whether a condition holds, where the values say.
    fn truth(&mut self, expr: &Expr) -> Option<bool> {
        match expr {
            Expr::Bool { value, .. } => Some(*value),
            Expr::Unary {
                op: ir::UnaryOp::Not,
                operand,
                ..
            } => self.truth(operand).map(|held| !held),
            Expr::Binary {
                op, left, right, ..
            } => self.compare(*op, left, right),
            other => self.read(other).and_then(|held| match held {
                Given::Bool(value) => Some(value),
                Given::Nothing => Some(false),
                _ => None,
            }),
        }
    }

    /// One comparison, where both sides are known.
    fn compare(&mut self, op: ir::BinaryOp, left: &Expr, right: &Expr) -> Option<bool> {
        use ir::BinaryOp as Op;
        if matches!(op, Op::And | Op::Or) {
            let (left, right) = (self.truth(left)?, self.truth(right)?);
            return Some(if matches!(op, Op::And) {
                left && right
            } else {
                left || right
            });
        }
        let (left, right) = (self.read(left)?, self.read(right)?);
        Some(match op {
            Op::Equal => left == right,
            Op::NotEqual => left != right,
            Op::Less | Op::LessOrEqual | Op::Greater | Op::GreaterOrEqual => {
                let (a, b) = (left.as_number()?, right.as_number()?);
                match op {
                    Op::Less => a < b,
                    Op::LessOrEqual => a <= b,
                    Op::Greater => a > b,
                    _ => a >= b,
                }
            }
            _ => return None,
        })
    }

    /// What an expression reads as, where the values answer it.
    fn read(&mut self, expr: &Expr) -> Option<Given> {
        match expr {
            Expr::Text { value, .. } => Some(Given::Text(value.clone())),
            Expr::Int { value, .. } => Some(Given::Whole(*value)),
            Expr::Number { value, .. } => Some(Given::Number(*value)),
            Expr::Bool { value, .. } => Some(Given::Bool(*value)),
            Expr::Nothing { .. } => Some(Given::Nothing),
            Expr::Ref { name, path, .. } => {
                let mut held = self.scope.get(name)?.clone();
                for step in path {
                    held = held.field(step)?.clone();
                }
                Some(held)
            }
            Expr::Unary { op, operand, .. } => {
                let held = self.read(operand)?;
                match op {
                    ir::UnaryOp::Not => Some(Given::Bool(!held.as_bool()?)),
                    ir::UnaryOp::Negate => Some(Given::Number(-held.as_number()?)),
                }
            }
            Expr::Binary {
                op, left, right, ..
            } => self.arithmetic(*op, left, right),
            Expr::Conditional {
                condition,
                then,
                otherwise,
                ..
            } => {
                if self.truth(condition)? {
                    self.read(then)
                } else {
                    self.read(otherwise)
                }
            }
            Expr::Call {
                builtin,
                receiver,
                args,
                ..
            } => self.call(*builtin, receiver, args),
            // A run of whole numbers is a list of its own positions, which is what a loop over
            // one walks. Without it a grid of places, a row of pips and a story's segment bars
            // each drew nothing at all.
            Expr::Range { start, end, .. } => {
                #[expect(
                    clippy::cast_possible_truncation,
                    reason = "a run a component draws is a handful of places, not a count to \
                              overflow"
                )]
                let (from, to) = (
                    self.read(start)?.as_number()? as i64,
                    self.read(end)?.as_number()? as i64,
                );
                Some(Given::List(
                    (from..to).map(Given::Whole).collect::<Vec<_>>(),
                ))
            }
            // A token read where a value goes is what the design says it is: a size written as
            // a token reached the scene as nothing at all, so a ring drawn twenty-four across
            // measured the nine-point hole inside it.
            Expr::Token { token, .. } => match self.token(token) {
                Some(TokenValue::Dimension { value } | TokenValue::Number { value }) => {
                    Some(Given::Number(*value))
                }
                Some(TokenValue::Duration { milliseconds }) => Some(Given::Number(*milliseconds)),
                // A colour, a text style and a fill are not numbers: they are named, and what
                // reads them asks for the token rather than for a figure.
                _ => Some(Given::Token(token.clone())),
            },
            // A turn is one number going round, which the arrangement reads. Where the component
            // is caught in that turn is said by whoever asked for the scene; a component at rest
            // is every turn at nought, which is what a reader who asked for less movement sees.
            Expr::Turn { turning, share, .. } => {
                let started = share
                    .as_ref()
                    .and_then(|share| {
                        let held = self.read(share)?;
                        self.counted(&held)
                    })
                    .unwrap_or(0.0);
                let moment = self
                    .against
                    .moment
                    .map_or(0.0, |moment| (moment + started).rem_euclid(1.0));
                Some(Given::Number(match turning {
                    ir::Turning::Over | ir::Turning::Once => moment,
                    // Out and back: as far out at the half as round and round is at the end.
                    ir::Turning::Back => 1.0 - (moment * 2.0 - 1.0).abs(),
                }))
            }
            // A translated phrase reads as its key here. What the key says is the app's catalogue,
            // which is not the compiler's to hold: a comparison against a reference image is told
            // the key and can be given the phrase by whoever has the catalogue.
            Expr::Translation { key, .. } => Some(Given::Text(format!("«{key}»"))),
            _ => None,
        }
    }

    /// What a value counts as where a number is wanted: a token standing for a length or a
    /// count is the number the design gave it, so a property handed one can be measured by and
    /// multiplied like any other number.
    fn counted(&self, given: &Given) -> Option<f64> {
        match given {
            Given::Token(token) => match self.token(token)? {
                TokenValue::Dimension { value } | TokenValue::Number { value } => Some(*value),
                TokenValue::Duration { milliseconds } => Some(*milliseconds),
                _ => None,
            },
            _ => given.as_number(),
        }
    }

    /// Arithmetic and comparison, read as a value.
    fn arithmetic(&mut self, op: ir::BinaryOp, left: &Expr, right: &Expr) -> Option<Given> {
        use ir::BinaryOp as Op;
        if matches!(
            op,
            Op::Equal
                | Op::NotEqual
                | Op::Less
                | Op::LessOrEqual
                | Op::Greater
                | Op::GreaterOrEqual
                | Op::And
                | Op::Or
        ) {
            return self.compare(op, left, right).map(Given::Bool);
        }
        let (a, b) = (self.read(left)?, self.read(right)?);
        // Adding words to words is joining them, which is what every language this reads does.
        if matches!(op, Op::Add)
            && let (Some(a), Some(b)) = (a.as_text(), b.as_text())
        {
            return Some(Given::Text(format!("{a}{b}")));
        }
        let (a, b) = (self.counted(&a)?, self.counted(&b)?);
        Some(Given::Number(match op {
            Op::Add => a + b,
            Op::Subtract => a - b,
            Op::Multiply => a * b,
            Op::Divide if b != 0.0 => a / b,
            Op::Remainder if b != 0.0 => a % b,
            _ => return None,
        }))
    }

    /// One of the calls the dialect carries.
    fn call(&mut self, builtin: ir::Builtin, receiver: &Expr, args: &[Expr]) -> Option<Given> {
        use ir::Builtin as Call;
        let on = self.read(receiver)?;
        let first = args.first().and_then(|arg| self.read(arg));
        Some(match builtin {
            #[expect(
                clippy::cast_possible_wrap,
                reason = "a list or a word a component draws is far smaller than a signed count"
            )]
            Call::Count => Given::Whole(match &on {
                Given::List(items) => items.len() as i64,
                Given::Text(text) => text.chars().count() as i64,
                _ => return None,
            }),
            Call::IsEmpty => Given::Bool(match &on {
                Given::List(items) => items.is_empty(),
                Given::Text(text) => text.is_empty(),
                _ => return None,
            }),
            Call::Trim => Given::Text(on.as_text()?.trim().to_owned()),
            Call::Uppercase => Given::Text(on.as_text()?.to_uppercase()),
            Call::Lowercase => Given::Text(on.as_text()?.to_lowercase()),
            Call::Round => Given::Number(self.counted(&on)?.round()),
            Call::Min => Given::Number(self.counted(&on)?.min(self.counted(&first?)?)),
            Call::Max => Given::Number(self.counted(&on)?.max(self.counted(&first?)?)),
            Call::Clamp => {
                let low = self.counted(&first?)?;
                let held = args.get(1).and_then(|arg| self.read(arg))?;
                let high = self.counted(&held)?;
                Given::Number(self.counted(&on)?.clamp(low, high))
            }
            Call::Text => Given::Text(written(&on)),
            Call::Contains => Given::Bool(match (&on, &first) {
                (Given::List(items), Some(one)) => items.contains(one),
                (Given::Text(text), Some(Given::Text(one))) => text.contains(one.as_str()),
                _ => return None,
            }),
            // A style at a size is a style, which is not a value a condition or a line reads.
            Call::At => return None,
        })
    }

    /// An attribute's value as a length, in the units a solver measures in.
    fn length_of(&mut self, attribute: &Attribute, id: &PieceId) -> Option<f64> {
        // A length the design named is what the design says; anything else is read as the number
        // it is. Asking the design first and giving up when it had nothing to say dropped every
        // length a component wrote as a plain number or took from a property of its own.
        let named = match self.resolved(attribute) {
            Some(TokenValue::Dimension { value } | TokenValue::Number { value }) => Some(*value),
            _ => None,
        };
        named.or_else(|| self.number_of(attribute, id))
    }

    /// An attribute's value as a colour.
    fn colour_of(&mut self, attribute: &Attribute, id: &PieceId) -> Option<Colour> {
        match self.resolved(attribute)? {
            TokenValue::Color { color } => {
                Some(Colour::new(color.red, color.green, color.blue, color.alpha))
            }
            // A fill that runs between colours is not one colour. The scene says so rather than
            // picking an end, because a comparison that read one end would call a gradient flat.
            TokenValue::Gradient { .. } => {
                self.unknown(
                    id,
                    "a fill that runs between colours is not one colour",
                    attribute.span,
                );
                None
            }
            _ => None,
        }
    }

    /// An attribute's value as a text style.
    fn type_of(&mut self, attribute: &Attribute, id: &PieceId) -> Option<TypeStyle> {
        // A style taken at a size the component works out keeps everything but the size.
        if let Some(Value::Expr {
            expr:
                Expr::Call {
                    builtin: ir::Builtin::At,
                    receiver,
                    args,
                    ..
                },
        }) = attribute.value.base()
        {
            let mut style = self.type_of_expr(receiver, id)?;
            if let Some(size) = args.first().and_then(|arg| self.read(arg))?.as_number() {
                style.size = size;
            }
            return Some(style);
        }
        set_from(self.resolved(attribute)?)
    }

    /// A text style named by an expression rather than by an attribute.
    fn type_of_expr(&mut self, expr: &Expr, id: &PieceId) -> Option<TypeStyle> {
        let Expr::Token { token, .. } = expr else {
            return None;
        };
        let held = self.token(token)?;
        let Some(style) = set_from(held) else {
            self.unknown(
                id,
                "a type style is named by something that is not one",
                diag::Span::default(),
            );
            return None;
        };
        Some(style)
    }

    /// An attribute's value as a size the component said.
    fn measure_of(&mut self, attribute: &Attribute, id: &PieceId) -> Option<Measure> {
        if let Some(Value::Width { width }) = attribute.value.base() {
            return Some(match width {
                ir::Width::Fit => Measure::Fit,
                ir::Width::Fill => Measure::Fill,
                ir::Width::FillWhen { when } => {
                    if self.truth(when)? {
                        Measure::Fill
                    } else {
                        Measure::Fit
                    }
                }
                ir::Width::Fixed { value } => Measure::Fixed { at: *value },
                ir::Width::Max { limit } => Measure::Most { at: *limit },
                ir::Width::Given { value } => {
                    let held = self.read(value)?;
                    Measure::Fixed {
                        at: self.counted(&held)?,
                    }
                }
                ir::Width::GivenMax { value } => {
                    let held = self.read(value)?;
                    Measure::Most {
                        at: self.counted(&held)?,
                    }
                }
            });
        }
        self.length_of(attribute, id)
            .map(|at| Measure::Fixed { at })
    }

    /// An attribute's value as a plain number.
    fn number_of(&mut self, attribute: &Attribute, _id: &PieceId) -> Option<f64> {
        match attribute.value.base()? {
            Value::Expr { expr } => {
                let held = self.read(expr)?;
                self.counted(&held)
            }
            Value::Token { token } => match self.token(token)? {
                TokenValue::Dimension { value } | TokenValue::Number { value } => Some(*value),
                TokenValue::Duration { milliseconds } => Some(*milliseconds),
                _ => None,
            },
            _ => None,
        }
    }

    /// An attribute's value as yes or no.
    fn bool_of(&mut self, attribute: &Attribute) -> Option<bool> {
        match attribute.value.base()? {
            Value::Expr { expr } => self.truth(expr),
            _ => None,
        }
    }

    /// A weight said on its own, as the hundreds a scale counts in.
    fn weight_of(&mut self, attribute: &Attribute) -> Option<u16> {
        let said = match attribute.value.base()? {
            Value::Keyword { keyword } => keyword.clone(),
            Value::Expr { expr } => self.read(expr)?.as_text()?.to_owned(),
            _ => return None,
        };
        tokens::FontWeight::from_name(&said).map(|weight| weight.0)
    }

    /// An attribute's value as words.
    fn text_of(&mut self, attribute: &Attribute, id: &PieceId) -> Option<String> {
        let value = attribute.value.base()?;
        self.text_of_value(value, id)
    }

    /// One value as words.
    fn text_of_value(&mut self, value: &Value, id: &PieceId) -> Option<String> {
        match value {
            Value::Expr { expr } => {
                let Some(held) = self.read(expr) else {
                    self.unknown(id, "a value nothing was given for", diag::Span::default());
                    return None;
                };
                Some(written(&held))
            }
            Value::Keyword { keyword } => Some(keyword.clone()),
            _ => None,
        }
    }

    /// What an attribute resolves to, where it names a token.
    fn resolved(&mut self, attribute: &Attribute) -> Option<&TokenValue> {
        let value = attribute.value.at(self.against.viewport.class)?;
        let named = match value {
            Value::Token { token }
            | Value::Expr {
                expr: Expr::Token { token, .. },
            } => token.clone(),
            // A property handed a token by its caller, or defaulting to one: the name stands in
            // the scope, and what it names is what the design decided.
            Value::Expr {
                expr: Expr::Ref { name, path, .. },
            } if path.is_empty() => match self.scope.get(name) {
                Some(Given::Token(token)) => token.clone(),
                _ => return None,
            },
            _ => return None,
        };
        self.against.tokens.get(
            &named,
            self.against.viewport.class,
            self.against.viewport.theme,
        )
    }

    /// One token, looked up for this width and appearance.
    fn token(&self, token: &ir::TokenRef) -> Option<&TokenValue> {
        self.against.tokens.get(
            token,
            self.against.viewport.class,
            self.against.viewport.theme,
        )
    }

    /// An attribute handed to another component, as a value that component can be given.
    fn value_as_given(&mut self, attribute: &Attribute, _id: &PieceId) -> Option<Given> {
        match attribute.value.base()? {
            Value::Expr { expr } => self.read(expr),
            Value::Keyword { keyword } => Some(Given::Text(keyword.clone())),
            Value::Token { token } => match self.token(token)? {
                TokenValue::Dimension { value } | TokenValue::Number { value } => {
                    Some(Given::Number(*value))
                }
                _ => None,
            },
            Value::Width { .. } => None,
        }
    }

    /// Record something the preview did not know.
    fn unknown(&mut self, piece: &PieceId, said: &str, at: diag::Span) {
        self.unknowns.push(Unknown {
            piece: piece.clone(),
            said: said.to_owned(),
            at,
        });
    }
}

/// A text style from the token that carries one.
fn set_from(held: &TokenValue) -> Option<TypeStyle> {
    let TokenValue::Typography { typography } = held else {
        return None;
    };
    Some(TypeStyle {
        size: typography.size,
        weight: typography.weight.0,
        family: typography.families.first().cloned(),
        line_height: typography.line_height,
        tracking: typography.letter_spacing,
    })
}

/// Put a name back to what it held before a loop bound it.
fn restore(scope: &mut BTreeMap<String, Given>, name: &str, held: Option<Given>) {
    match held {
        Some(value) => {
            scope.insert(name.to_owned(), value);
        }
        None => {
            scope.remove(name);
        }
    }
}

/// Which side of a box an attribute's name names.
fn side(edges: &mut Edges, name: &str, space: f64) {
    match name {
        "padding-top" => edges.top = space,
        "padding-bottom" => edges.bottom = space,
        "padding-leading" => edges.leading = space,
        "padding-trailing" => edges.trailing = space,
        "padding-x" => {
            edges.leading = space;
            edges.trailing = space;
        }
        "padding-y" => {
            edges.top = space;
            edges.bottom = space;
        }
        _ => {}
    }
}

/// A value as a line of words would read it.
///
/// A number is written the way a component's own language writes one rather than the way a reader's
/// place does: what a place does to a figure is the application's, and a preview that guessed at it
/// would be comparing its guess against the app.
fn written(value: &Given) -> String {
    match value {
        Given::Text(text) => text.clone(),
        Given::Whole(whole) => whole.to_string(),
        Given::Number(number) => {
            if number.fract() == 0.0 {
                format!("{number:.0}")
            } else {
                number.to_string()
            }
        }
        Given::Bool(held) => held.to_string(),
        // A token drawn where words go is the name the design gave it, which is what a report
        // and a reader both want to see rather than a resolved number.
        Given::Token(token) => format!("{}.{}", token.kind.prefix(), token.name),
        Given::List(items) => items.iter().map(written).collect::<Vec<_>>().join(", "),
        // An absence reads as nothing, and so does a model: a line that drew a model would be
        // drawing the shape of a thing rather than anything about it.
        Given::Nothing | Given::Record(_) => String::new(),
    }
}

/// One style laid over another: what the caller said about where a component sits wins, and
/// what the component says about itself fills the rest.
fn over(caller: Style, own: Style) -> Style {
    Style {
        gap: caller.gap.or(own.gap),
        padding: caller.padding.or(own.padding),
        ground: caller.ground.or(own.ground),
        ink: caller.ink.or(own.ink),
        corner: caller.corner.or(own.corner),
        width: caller.width.or(own.width),
        height: caller.height.or(own.height),
        type_style: caller.type_style.or(own.type_style),
        opacity: caller.opacity.or(own.opacity),
        aspect: caller.aspect.or(own.aspect),
        padding_outside: caller.padding_outside || own.padding_outside,
    }
}
