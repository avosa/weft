//! The view tree: primitives, attributes, handlers and the structural nodes around them.

use diag::Span;
use serde::{Deserialize, Serialize};

use crate::expr::Expr;
use crate::ty::TokenRef;
use crate::width::{Responsive, WidthClass};

/// A primitive every platform has a real component for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Primitive {
    /// Children stacked top to bottom.
    VStack,
    /// Children laid out left to right, mirrored in a right-to-left layout.
    HStack,
    /// Children drawn over one another.
    ZStack,
    /// Text, with a type style and a line limit.
    Text,
    /// A picture from a URL or a bundled asset.
    Image,
    /// A control that does something when it is tapped.
    Button,
    /// A lazily drawn, scrolling collection with explicit item keys.
    List,
    /// A lazily drawn grid of a fixed number of columns, each column an equal share of the width.
    /// Half of what a catalogue is: gifts, packs, layouts, looks.
    Grid,
    /// Flexible empty space.
    Spacer,
    /// A scrolling container for content that is not a list.
    Scroll,
    /// A thin rule between sections.
    Divider,
    /// A row whose children wrap at its edge, like words in a paragraph.
    Flow,
    /// A mark that something is being waited on: a ring that goes round, drawn in its foreground.
    Progress,
    /// Where the children a caller passes are drawn. A component with one takes content the way a
    /// platform's own container does, which is how a row with a switch at its end stays one row.
    Slot,
}

impl Primitive {
    /// Every primitive, in the order documentation lists them.
    pub const ALL: [Primitive; 14] = [
        Primitive::VStack,
        Primitive::HStack,
        Primitive::ZStack,
        Primitive::Text,
        Primitive::Image,
        Primitive::Button,
        Primitive::List,
        Primitive::Grid,
        Primitive::Spacer,
        Primitive::Scroll,
        Primitive::Divider,
        Primitive::Flow,
        Primitive::Progress,
        Primitive::Slot,
    ];

    /// The name as it is written in a template.
    pub const fn name(self) -> &'static str {
        match self {
            Self::VStack => "VStack",
            Self::HStack => "HStack",
            Self::ZStack => "ZStack",
            Self::Text => "Text",
            Self::Image => "Image",
            Self::Button => "Button",
            Self::List => "List",
            Self::Grid => "Grid",
            Self::Spacer => "Spacer",
            Self::Scroll => "Scroll",
            Self::Divider => "Divider",
            Self::Flow => "Flow",
            Self::Progress => "Progress",
            Self::Slot => "Slot",
        }
    }

    /// The primitive a name stands for.
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|p| p.name() == name)
    }

    /// Whether the primitive takes children at all.
    pub const fn takes_children(self) -> bool {
        !matches!(
            self,
            Self::Image | Self::Spacer | Self::Divider | Self::Progress | Self::Slot
        )
    }

    /// Whether the primitive takes text and inline elements rather than a view tree.
    /// The axes of the contract this primitive speaks for. A section it has no axis for is not a
    /// section it left unsaid: a spacer has no type, and a rule has no words.
    pub fn axes(self) -> &'static [crate::contract::Axis] {
        use crate::contract::Axis::{
            Accessibility, Colour, Edges, Geometry, Interaction, Spacing, Type,
        };
        match self {
            // What paints with a colour of its own is a word, a rule and a waiting mark: a
            // container that paints nothing is not a container that forgot to.
            Self::Text => &[Geometry, Type, Colour, Accessibility],
            Self::Button => &[Geometry, Spacing, Edges, Interaction, Accessibility],
            Self::Image => &[Geometry, Accessibility],
            Self::Progress => &[Geometry, Colour, Accessibility],
            Self::VStack | Self::HStack | Self::ZStack | Self::List | Self::Grid | Self::Flow => {
                &[Geometry, Spacing, Edges]
            }
            Self::Scroll => &[Geometry, Spacing],
            Self::Divider => &[Geometry, Colour],
            Self::Spacer | Self::Slot => &[Geometry],
        }
    }

    /// Whether the primitive takes text and inline elements rather than a view tree.
    pub const fn takes_text(self) -> bool {
        matches!(self, Self::Text)
    }

    /// Whether the primitive responds to a tap, which makes a label and a touch target required.
    pub const fn is_interactive(self) -> bool {
        matches!(self, Self::Button)
    }

    /// Whether the primitive scrolls, so one inside another is a layout mistake.
    pub const fn scrolls(self) -> bool {
        matches!(self, Self::List | Self::Scroll)
    }

    /// Whether the primitive draws its children in a line, and so takes a spacing value.
    pub const fn is_stack(self) -> bool {
        matches!(self, Self::VStack | Self::HStack | Self::ZStack)
    }
}

/// What an element is.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "element", rename_all = "snake_case")]
pub enum ElementKind {
    /// One of Weft's own primitives.
    Primitive {
        /// Which one.
        primitive: Primitive,
    },
    /// Another Weft component in the same project.
    Component {
        /// Its name.
        name: String,
    },
    /// A component declared in Weft and written by hand on each platform.
    Extern {
        /// Its name.
        name: String,
    },
}

impl ElementKind {
    /// The name as it is written in a template.
    pub fn name(&self) -> &str {
        match self {
            Self::Primitive { primitive } => primitive.name(),
            Self::Component { name } | Self::Extern { name } => name,
        }
    }

    /// The primitive, when the element is one.
    pub fn primitive(&self) -> Option<Primitive> {
        match self {
            Self::Primitive { primitive } => Some(*primitive),
            _ => None,
        }
    }
}

/// How wide an element is allowed to be.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "width", rename_all = "snake_case")]
pub enum Width {
    /// As wide as its content.
    Fit,
    /// As wide as its parent allows.
    Fill,
    /// As wide as its parent allows where a condition holds, and as wide as its content where it
    /// does not.
    ///
    /// A word in a row that shares its width evenly fills; the same word in a row that hugs its
    /// words does not. Every platform writes this one: a conditional maximum on iOS, a modifier
    /// chosen on Android, a grow that is on or off on the web.
    FillWhen {
        /// What says it fills.
        when: Box<crate::expr::Expr>,
    },
    /// As wide as its parent allows, up to a limit.
    Max {
        /// The limit, in density-independent units.
        limit: f64,
    },
    /// Exactly this wide, which an author has confirmed is intended.
    Fixed {
        /// The width, in density-independent units.
        value: f64,
    },
    /// As wide as its parent allows, up to a limit worked out as the component draws.
    ///
    /// A panel that may take two thirds of the screen and no more, where two thirds is a number
    /// only the screen knows. The literal form stays separate for the same reason `Fixed` does: a
    /// literal is checked against a phone-only design and a worked-out one cannot be.
    GivenMax {
        /// What says the limit, in density-independent units.
        value: Box<crate::expr::Expr>,
    },
    /// Exactly as wide as a value says, worked out as the component draws.
    ///
    /// A bar whose height is the beat it is on, or a block a caller sizes: the number is not known
    /// when the component is written, only when it is drawn. A literal stays a literal, because a
    /// fixed width is checked against a phone-only design and a worked-out one cannot be.
    Given {
        /// What says how wide, in density-independent units.
        value: Box<crate::expr::Expr>,
    },
}

impl Width {
    /// The width Weft gives an element that says nothing.
    pub const fn default_width() -> Self {
        Self::Fit
    }

    /// Whether this width cannot adapt above the compact class.
    pub fn is_rigid(&self) -> bool {
        matches!(self, Self::Fixed { .. })
    }
}

/// A value given to an attribute.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "value", rename_all = "snake_case")]
pub enum Value {
    /// An expression, which may be a literal.
    Expr {
        /// The expression.
        expr: Expr,
    },
    /// A design token.
    Token {
        /// Which token.
        token: TokenRef,
    },
    /// A width.
    Width {
        /// Which width.
        width: Width,
    },
    /// A name from a fixed set, such as an alignment or an image fit.
    Keyword {
        /// The name, as written.
        keyword: String,
    },
}

impl Value {
    /// The expression, when the value is one.
    pub fn expr(&self) -> Option<&Expr> {
        match self {
            Self::Expr { expr } => Some(expr),
            _ => None,
        }
    }

    /// The token, when the value is one, including a token written as an expression.
    pub fn token(&self) -> Option<&TokenRef> {
        match self {
            Self::Token { token }
            | Self::Expr {
                expr: Expr::Token { token, .. },
            } => Some(token),
            _ => None,
        }
    }
}

/// One attribute of an element, which may differ by width class.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Attribute {
    /// The attribute's name, in the spelling Weft uses, such as `line-limit`.
    pub name: String,
    /// The value, per width class.
    pub value: Responsive<Value>,
    /// Where it was written.
    #[serde(default, skip_serializing_if = "crate::node::span_is_zero")]
    pub span: Span,
}

impl Attribute {
    /// An attribute with the same value at every width.
    pub fn uniform(name: impl Into<String>, value: Value, span: Span) -> Self {
        Self {
            name: name.into(),
            value: Responsive::uniform(value),
            span,
        }
    }

    /// The value at `class`.
    pub fn at(&self, class: WidthClass) -> Option<&Value> {
        self.value.at(class)
    }

    /// Whether the attribute has the same value at every width.
    pub fn is_uniform(&self) -> bool {
        self.value.is_uniform()
    }
}

pub(crate) fn span_is_zero(span: &Span) -> bool {
    *span == Span::ZERO
}

/// What happens when an element reports an event.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Handler {
    /// The event, such as `tap` or `change`.
    pub event: String,
    /// The action to take.
    pub action: Action,
    /// Where it was written.
    #[serde(default, skip_serializing_if = "crate::node::span_is_zero")]
    pub span: Span,
}

/// The action an event handler takes.
///
/// Business logic stays in native code, so the set is small on purpose: tell the host, or change
/// a piece of local state.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "action", rename_all = "snake_case")]
pub enum Action {
    /// Report a declared event to the host.
    Emit {
        /// The declared event's name.
        event: String,
        /// The payload, in the order the event declares it.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        args: Vec<Expr>,
    },
    /// Give a piece of local state a new value.
    SetState {
        /// The state's name.
        name: String,
        /// The new value.
        value: Expr,
    },
    /// Flip a boolean piece of local state.
    ToggleState {
        /// The state's name.
        name: String,
    },
}

/// What assistive technology is told about an element.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Accessibility {
    /// What the element is called, when its own content does not say.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<Value>,
    /// What happens when it is activated.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hint: Option<Value>,
    /// What it reads as right now, where the element is a value rather than a thing: a dial's own
    /// figure, a rating, a share. Said apart from the name, because a reader announcing a slider
    /// says the name once and the value every time it moves.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<Value>,
    /// Whether the element is decoration a screen reader should skip.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub hidden: bool,
    /// Whether the element and its children read as one thing.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub merge_children: bool,
    /// Whether the element is a heading, which a reader lists and jumps between.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub heading: bool,
    /// Whether the element is the chosen one of its kind right now, as a reader is told it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub selected: Option<Value>,
    /// Where the element falls in the order a screen reader walks the screen, where that order is
    /// not the order it is written in. Higher is read first, so the one thing a reader should
    /// meet before the rest carries the larger number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub order: Option<Value>,
}

impl Accessibility {
    /// Whether anything was said at all.
    pub fn is_empty(&self) -> bool {
        self.label.is_none()
            && self.hint.is_none()
            && self.value.is_none()
            && !self.hidden
            && !self.merge_children
            && !self.heading
            && self.selected.is_none()
            && self.order.is_none()
    }
}

/// An element in the view tree.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Element {
    /// What the element is.
    pub kind: ElementKind,
    /// Its attributes.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub attributes: Vec<Attribute>,
    /// Its event handlers.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub handlers: Vec<Handler>,
    /// What assistive technology is told.
    #[serde(default, skip_serializing_if = "Accessibility::is_empty")]
    pub a11y: Accessibility,
    /// Its children.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub children: Vec<Node>,
    /// What is drawn over it, at the size it ended up.
    ///
    /// A stack layers views and takes the size of the largest; an overlay takes the size of what
    /// it is drawn over, which is the difference between a hairline that follows a bubble's edge
    /// and one that decides how big the bubble is. Each platform has its own word for it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub overlay: Option<Box<Overlay>>,
    /// Where it was written.
    #[serde(default, skip_serializing_if = "crate::node::span_is_zero")]
    pub span: Span,
}

/// What is drawn over an element, and where in it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Overlay {
    /// Where the layer sits within what it covers.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub alignment: Option<String>,
    /// What is drawn.
    pub body: Node,
}

/// Whether an attribute is said around an element rather than handed to it.
///
/// A component takes what it declares as arguments and nothing else: these are said around it,
/// the way they are said around a primitive. Without the line, a nudge on an adapter was written
/// as a parameter the adapter has never had.
///
/// A corner, a ground and an edge are deliberately not here. An adapter may own any of them — a
/// shimmer clips its own gradient, so it takes the radius itself — and a component that declares
/// one would have it taken off it.
pub fn placement(name: &str) -> bool {
    matches!(
        name,
        "slot"
            | "width"
            | "height"
            | "aspect"
            | "width-share"
            | "height-share"
            | "padding"
            | "padding-top"
            | "padding-bottom"
            | "padding-leading"
            | "padding-trailing"
            | "padding-x"
            | "padding-y"
            | "opacity"
            | "visible"
            | "disabled"
            | "rotation"
            | "scale"
            | "nudge-x"
            | "nudge-y"
            | "shadow"
            | "shadow-radius"
            | "shadow-cast"
            | "motion"
            | "motion-value"
    )
}

/// Whether an attribute is one a platform says around an element rather than inside its call.
///
/// Each language splits the same element's attributes differently: Compose says a text's style in
/// the call and its padding in a modifier, Swift says both as modifiers in a row. So the order an
/// element's attributes are read in is partly the source language's, not the component's.
///
/// What is said around an element is where it is drawn, and in `SwiftUI` that order is the
/// layout: a frame before a padding is not a frame after one. So the order within this group is
/// the component's own and is never touched. Everything else — a type style, a weight, a colour —
/// changes nothing about where anything is drawn, and is held at the front, which is where every
/// language's own reader puts it.
fn around(name: &str) -> bool {
    matches!(
        name,
        "width"
            | "height"
            | "width-share"
            | "height-share"
            | "aspect"
            | "padding"
            | "padding-top"
            | "padding-bottom"
            | "padding-leading"
            | "padding-trailing"
            | "padding-x"
            | "padding-y"
            | "background"
            | "border"
            | "border-width"
            | "border-dash"
            | "radius"
            | "corner-radius"
            | "radius-top"
            | "radius-bottom"
            | "shadow"
            | "shadow-radius"
            | "opacity"
            | "visible"
            | "disabled"
            | "rotation"
            | "scale"
            | "nudge-x"
            | "nudge-y"
            | "motion"
            | "motion-value"
    )
}

impl Element {
    /// Put the attributes in the one order every language's reader produces.
    pub fn canonical(&mut self) {
        self.attributes
            .sort_by_key(|attribute| usize::from(around(&attribute.name)));
        for child in &mut self.children {
            child.canonical();
        }
    }

    /// The name this slot is filled by, where it has one. A component whose slots are named takes
    /// one block per name, so a caller never has to tell two different slots apart by number.
    pub fn slot_name(&self) -> Option<&str> {
        match self.attribute("name")?.value.base()? {
            Value::Expr {
                expr: Expr::Text { value, .. },
            } => Some(value),
            _ => None,
        }
    }

    /// An element of `kind` with nothing on it.
    pub fn new(kind: ElementKind, span: Span) -> Self {
        Self {
            kind,
            attributes: Vec::new(),
            handlers: Vec::new(),
            a11y: Accessibility::default(),
            children: Vec::new(),
            overlay: None,
            span,
        }
    }

    /// A primitive element.
    pub fn primitive(primitive: Primitive, span: Span) -> Self {
        Self::new(ElementKind::Primitive { primitive }, span)
    }

    /// The attribute with this name, if it was given.
    pub fn attribute(&self, name: &str) -> Option<&Attribute> {
        self.attributes.iter().find(|a| a.name == name)
    }

    /// The handler for this event, if there is one.
    pub fn handler(&self, event: &str) -> Option<&Handler> {
        self.handlers.iter().find(|h| h.event == event)
    }

    /// Whether any attribute differs by width class.
    pub fn is_responsive(&self) -> bool {
        self.attributes.iter().any(|a| !a.is_uniform())
    }
}

/// Whether a text part draws a value that may be absent, so an emitter writes a fallback.
///
/// An author who guards a line with `if detail != nil` has already said what absent means: the
/// line is not drawn. Writing `Optional("x")` onto a screen is never what anyone meant.
pub fn draws_optional(expr: &Expr, optionals: &[String]) -> bool {
    matches!(expr, Expr::Ref { name, path, .. } if path.is_empty() && optionals.contains(name))
}

/// Whether the expression is already text, so drawing it needs no template around it. A bare
/// reference is text when the name it reads holds text.
pub fn draws_plain_text(expr: &Expr, texts: &[String]) -> bool {
    expr.is_text()
        || matches!(expr, Expr::Ref { name, path, .. } if path.is_empty() && texts.contains(name))
}

/// A piece of text, which may be interrupted by interpolation.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "part", rename_all = "snake_case")]
pub enum TextPart {
    /// Characters written literally.
    Literal {
        /// The characters.
        text: String,
    },
    /// A value written between braces.
    Interpolation {
        /// The expression.
        expr: Expr,
    },
}

/// A node in the view tree.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "node", rename_all = "snake_case")]
pub enum Node {
    /// An element.
    Element {
        /// The element.
        #[serde(flatten)]
        element: Box<Element>,
    },
    /// Text content, with any interpolation in place.
    Text {
        /// The pieces, in order.
        parts: Vec<TextPart>,
        /// Where it was written.
        #[serde(default, skip_serializing_if = "crate::node::span_is_zero")]
        span: Span,
    },
    /// A chain of conditions, each with what to draw, and an optional fallback.
    Conditional {
        /// Each condition with its branch, in the order they were written.
        branches: Vec<Branch>,
        /// What to draw when nothing matched.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        fallback: Option<Box<Node>>,
        /// Where it was written.
        #[serde(default, skip_serializing_if = "crate::node::span_is_zero")]
        span: Span,
    },
    /// One child per item of a list.
    Each {
        /// The name the item is bound to.
        item: String,
        /// The name the index is bound to, when one was asked for.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        index: Option<String>,
        /// The list.
        list: Expr,
        /// What identifies an item, so every platform's lazy container can recycle correctly.
        key: Expr,
        /// What to draw for each item.
        body: Box<Node>,
        /// Where it was written.
        #[serde(default, skip_serializing_if = "crate::node::span_is_zero")]
        span: Span,
    },
    /// A different structure per width class.
    Adaptive {
        /// What to draw at each class, inheriting from the next smaller one.
        arms: Responsive<Node>,
        /// Whether the switch reads the window rather than the space the parent gave.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        by_window: bool,
        /// Where it was written.
        #[serde(default, skip_serializing_if = "crate::node::span_is_zero")]
        span: Span,
    },
    /// Several nodes with no element around them.
    Fragment {
        /// The nodes, in order.
        children: Vec<Node>,
        /// Where it was written.
        #[serde(default, skip_serializing_if = "crate::node::span_is_zero")]
        span: Span,
    },
}

/// One condition and what it draws.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Branch {
    /// The condition.
    pub condition: Expr,
    /// What to draw when it holds.
    pub body: Node,
}

impl Node {
    /// Put every element's attributes in the one order every language's reader produces.
    pub fn canonical(&mut self) {
        match self {
            Self::Element { element } => element.canonical(),
            Self::Conditional {
                branches, fallback, ..
            } => {
                for branch in branches {
                    branch.body.canonical();
                }
                if let Some(fallback) = fallback {
                    fallback.canonical();
                }
            }
            Self::Each { body, .. } => body.canonical(),
            Self::Adaptive { arms, .. } => {
                for arm in arms.values_mut() {
                    arm.canonical();
                }
            }
            Self::Fragment { children, .. } => {
                for child in children {
                    child.canonical();
                }
            }
            Self::Text { .. } => {}
        }
    }

    /// An element node.
    pub fn element(element: Element) -> Self {
        Self::Element {
            element: Box::new(element),
        }
    }

    /// Where the node was written.
    pub fn span(&self) -> Span {
        match self {
            Self::Element { element } => element.span,
            Self::Text { span, .. }
            | Self::Conditional { span, .. }
            | Self::Each { span, .. }
            | Self::Adaptive { span, .. }
            | Self::Fragment { span, .. } => *span,
        }
    }

    /// Every primitive drawn anywhere under this node, each once, in the order first met.
    ///
    /// A target that draws a primitive with something the file has to import asks this, so it
    /// imports what the component actually draws and nothing else.
    #[must_use]
    pub fn primitives(&self) -> Vec<Primitive> {
        let mut out = Vec::new();
        self.gather_primitives(&mut out);
        out
    }

    fn gather_primitives(&self, out: &mut Vec<Primitive>) {
        if let Self::Element { element } = self
            && let Some(primitive) = element.kind.primitive()
            && !out.contains(&primitive)
        {
            out.push(primitive);
        }
        for child in self.children() {
            child.gather_primitives(out);
        }
    }

    /// The nodes directly inside this one.
    pub fn children(&self) -> Vec<&Node> {
        match self {
            // What an element draws over itself is part of it. Left out, every pass that walks
            // the tree was blind inside an overlay: a component whose overlay held the only
            // stack in it was written calling one and importing nothing.
            Self::Element { element } => element
                .children
                .iter()
                .chain(element.overlay.iter().map(|over| &over.body))
                .collect(),
            Self::Text { .. } => Vec::new(),
            Self::Conditional {
                branches, fallback, ..
            } => branches
                .iter()
                .map(|b| &b.body)
                .chain(fallback.iter().map(std::convert::AsRef::as_ref))
                .collect(),
            Self::Each { body, .. } => vec![body],
            Self::Adaptive { arms, .. } => arms.entries().map(|(_, n)| n).collect(),
            Self::Fragment { children, .. } => children.iter().collect(),
        }
    }

    /// Call `f` on this node and every node inside it, outermost first.
    pub fn visit<'a>(&'a self, f: &mut impl FnMut(&'a Node)) {
        f(self);
        for child in self.children() {
            child.visit(f);
        }
    }

    /// Call `f` on every expression in the subtree, so a pass can resolve or check them.
    pub fn visit_exprs<'a>(&'a self, f: &mut impl FnMut(&'a Expr)) {
        self.visit(&mut |node| match node {
            Self::Element { element } => {
                for attribute in &element.attributes {
                    for (_, value) in attribute.value.entries() {
                        if let Some(expr) = value.expr() {
                            f(expr);
                        }
                    }
                }
                for handler in &element.handlers {
                    match &handler.action {
                        Action::Emit { args, .. } => args.iter().for_each(&mut *f),
                        Action::SetState { value, .. } => f(value),
                        Action::ToggleState { .. } => {}
                    }
                }
                for value in [&element.a11y.label, &element.a11y.hint, &element.a11y.value]
                    .into_iter()
                    .flatten()
                {
                    if let Some(expr) = value.expr() {
                        f(expr);
                    }
                }
            }
            Self::Text { parts, .. } => {
                for part in parts {
                    if let TextPart::Interpolation { expr } = part {
                        f(expr);
                    }
                }
            }
            Self::Conditional { branches, .. } => {
                for branch in branches {
                    f(&branch.condition);
                }
            }
            Self::Each { list, key, .. } => {
                f(list);
                f(key);
            }
            Self::Adaptive { .. } | Self::Fragment { .. } => {}
        });
    }

    /// How many elements the subtree holds, so a warning can tell a leaf from a screen.
    pub fn element_count(&self) -> usize {
        let mut count = 0;
        self.visit(&mut |node| {
            if matches!(node, Self::Element { .. }) {
                count += 1;
            }
        });
        count
    }

    /// Whether anything in the subtree differs by width class.
    pub fn is_responsive(&self) -> bool {
        let mut responsive = false;
        self.visit(&mut |node| match node {
            Self::Adaptive { .. } => responsive = true,
            Self::Element { element } if element.is_responsive() => responsive = true,
            _ => {}
        });
        responsive
    }

    /// Whether anything in the tree reads the width the parent gave.
    ///
    /// An attribute that differs by class and a switch over the parent's width both do; a switch
    /// over the window's width does not, and a component with only that needs no parent reader.
    pub fn reads_parent_width(&self) -> bool {
        let mut reads = false;
        self.visit(&mut |node| match node {
            Self::Adaptive { by_window, .. } if !by_window => reads = true,
            Self::Element { element } if element.is_responsive() => reads = true,
            _ => {}
        });
        reads
    }

    /// Whether anything in the tree switches on the window's width rather than the parent's.
    ///
    /// The two are different readers on every platform, and a component that asks for the window
    /// has to be given it, so this is what tells an emitter to write that reader as well.
    pub fn reads_window_width(&self) -> bool {
        let mut reads = false;
        self.visit(&mut |node| {
            if matches!(
                node,
                Self::Adaptive {
                    by_window: true,
                    ..
                }
            ) {
                reads = true;
            }
        });
        reads
    }

    /// Whether the subtree holds a list, a grid or multi-column content, which a phone-only
    /// design usually gets wrong at a wider width.
    pub fn holds_collection(&self) -> bool {
        let mut found = false;
        self.visit(&mut |node| {
            if let Self::Element { element } = node
                && element.kind.primitive().is_some_and(Primitive::scrolls)
            {
                found = true;
            }
            if matches!(node, Self::Each { .. }) {
                found = true;
            }
        });
        found
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ty::TokenKind;

    fn text(content: &str) -> Node {
        Node::Text {
            parts: vec![TextPart::Literal {
                text: content.to_owned(),
            }],
            span: Span::ZERO,
        }
    }

    fn row() -> Node {
        let mut stack = Element::primitive(Primitive::HStack, Span::ZERO);
        stack.attributes.push(Attribute::uniform(
            "spacing",
            Value::Token {
                token: TokenRef::new(TokenKind::Dimension, "md"),
            },
            Span::ZERO,
        ));
        let mut label = Element::primitive(Primitive::Text, Span::ZERO);
        label.children.push(text("Like"));
        stack.children.push(Node::element(label));
        Node::element(stack)
    }

    #[test]
    fn primitives_declare_what_they_accept() {
        assert!(Primitive::VStack.takes_children());
        assert!(!Primitive::Image.takes_children());
        assert!(!Primitive::Spacer.takes_children());
        assert!(Primitive::Text.takes_text());
        assert!(Primitive::Button.is_interactive());
        assert!(Primitive::List.scrolls());
        assert!(Primitive::ZStack.is_stack());
        assert_eq!(Primitive::from_name("VStack"), Some(Primitive::VStack));
        assert_eq!(Primitive::from_name("div"), None);
    }

    #[test]
    fn counts_the_elements_in_a_subtree() {
        assert_eq!(row().element_count(), 2);
        assert_eq!(text("hi").element_count(), 0);
    }

    #[test]
    fn notices_a_collection_that_has_to_adapt() {
        let list = Node::element(Element::primitive(Primitive::List, Span::ZERO));
        assert!(list.holds_collection());
        assert!(!row().holds_collection());
        let each = Node::Each {
            item: "post".into(),
            index: None,
            list: Expr::name("posts", Span::ZERO),
            key: Expr::name("post", Span::ZERO),
            body: Box::new(row()),
            span: Span::ZERO,
        };
        assert!(each.holds_collection());
    }

    #[test]
    fn an_attribute_per_class_makes_an_element_responsive() {
        let mut element = Element::primitive(Primitive::VStack, Span::ZERO);
        element.attributes.push(Attribute {
            name: "columns".into(),
            value: Responsive::from_classes([
                (
                    WidthClass::Compact,
                    Value::Expr {
                        expr: Expr::Int {
                            value: 1,
                            span: Span::ZERO,
                        },
                    },
                ),
                (
                    WidthClass::Medium,
                    Value::Expr {
                        expr: Expr::Int {
                            value: 2,
                            span: Span::ZERO,
                        },
                    },
                ),
            ]),
            span: Span::ZERO,
        });
        assert!(element.is_responsive());
        assert!(Node::element(element).is_responsive());
        assert!(!row().is_responsive());
    }

    #[test]
    fn walks_every_expression_in_the_tree() {
        let mut button = Element::primitive(Primitive::Button, Span::ZERO);
        button.handlers.push(Handler {
            event: "tap".into(),
            action: Action::Emit {
                event: "like".into(),
                args: vec![Expr::name("post", Span::ZERO)],
            },
            span: Span::ZERO,
        });
        button.a11y.label = Some(Value::Expr {
            expr: Expr::Text {
                value: "Like".into(),
                span: Span::ZERO,
            },
        });
        let node = Node::element(button);
        let mut seen = Vec::new();
        node.visit_exprs(&mut |e| seen.push(e.to_string()));
        assert_eq!(seen, vec!["post".to_owned(), "'Like'".to_owned()]);
    }

    #[test]
    fn a_fixed_width_is_the_rigid_one() {
        assert!(Width::Fixed { value: 320.0 }.is_rigid());
        assert!(!Width::Fill.is_rigid());
        assert!(!Width::Max { limit: 640.0 }.is_rigid());
        assert_eq!(Width::default_width(), Width::Fit);
    }

    #[test]
    fn an_attribute_value_finds_a_token_written_either_way() {
        let direct = Value::Token {
            token: TokenRef::new(TokenKind::Color, "surface"),
        };
        let as_expr = Value::Expr {
            expr: Expr::Token {
                token: TokenRef::new(TokenKind::Color, "surface"),
                span: Span::ZERO,
            },
        };
        assert_eq!(direct.token(), as_expr.token());
    }

    #[test]
    fn round_trips_through_json() {
        let node = row();
        let text = serde_json::to_string(&node).unwrap();
        let back: Node = serde_json::from_str(&text).unwrap();
        assert_eq!(node, back);
    }
}
