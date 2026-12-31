//! The expression grammar every reader narrows to and every emitter can write.
//!
//! Literals, references, indexing, a short list of calls, arithmetic, comparison, logic and the
//! conditional operator. Anything larger belongs in a native view model.

use std::fmt;

use diag::Span;
use serde::{Deserialize, Serialize};

use crate::ty::TokenRef;

/// Where a reference's first name comes from.
///
/// A reader leaves this [`Binding::Unresolved`]; the check pass resolves it, and an emitter
/// refuses to write an unresolved reference, so a typo can never reach generated code.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Binding {
    /// Not yet resolved by the check pass.
    #[default]
    Unresolved,
    /// A declared prop.
    Prop,
    /// A `ref`, which becomes `@State`, `mutableStateOf` and `ref`.
    State,
    /// A `computed`, which becomes a computed property, a `remember` and a `computed`.
    Computed,
    /// The item of the enclosing loop.
    LoopItem,
    /// The index of the enclosing loop.
    LoopIndex,
    /// The payload of the enclosing event handler.
    EventPayload,
}

impl Binding {
    /// Whether the binding can change while the component is on screen.
    pub const fn is_mutable(self) -> bool {
        matches!(self, Self::State)
    }

    /// The word a diagnostic uses for this binding.
    pub const fn word(self) -> &'static str {
        match self {
            Self::Unresolved => "name",
            Self::Prop => "prop",
            Self::State => "state",
            Self::Computed => "computed value",
            Self::LoopItem => "loop item",
            Self::LoopIndex => "loop index",
            Self::EventPayload => "event payload",
        }
    }
}

/// A unary operator.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum UnaryOp {
    /// Logical negation.
    Not,
    /// Arithmetic negation.
    Negate,
}

impl UnaryOp {
    /// The operator as it is written in every one of the three languages.
    pub const fn symbol(self) -> &'static str {
        match self {
            Self::Not => "!",
            Self::Negate => "-",
        }
    }
}

/// A binary operator.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BinaryOp {
    /// Addition, or text joining when either side is text.
    Add,
    /// Subtraction.
    Subtract,
    /// Multiplication.
    Multiply,
    /// Division.
    Divide,
    /// Remainder.
    Remainder,
    /// Equality.
    Equal,
    /// Inequality.
    NotEqual,
    /// Less than.
    Less,
    /// Less than or equal.
    LessOrEqual,
    /// Greater than.
    Greater,
    /// Greater than or equal.
    GreaterOrEqual,
    /// Logical and.
    And,
    /// Logical or.
    Or,
    /// The value on the left, or the one on the right when it is absent.
    Coalesce,
}

impl BinaryOp {
    /// Whether the operator yields a boolean whatever its operands are.
    pub const fn is_comparison(self) -> bool {
        matches!(
            self,
            Self::Equal
                | Self::NotEqual
                | Self::Less
                | Self::LessOrEqual
                | Self::Greater
                | Self::GreaterOrEqual
        )
    }

    /// Whether the operator combines conditions.
    pub const fn is_logical(self) -> bool {
        matches!(self, Self::And | Self::Or)
    }

    /// Whether the operator does arithmetic.
    pub const fn is_arithmetic(self) -> bool {
        matches!(
            self,
            Self::Add | Self::Subtract | Self::Multiply | Self::Divide | Self::Remainder
        )
    }

    /// The same comparison with its sides swapped, so `0 != count(x)` folds as `count(x) != 0`.
    pub const fn flipped(self) -> Self {
        match self {
            Self::Less => Self::Greater,
            Self::Greater => Self::Less,
            Self::LessOrEqual => Self::GreaterOrEqual,
            Self::GreaterOrEqual => Self::LessOrEqual,
            other => other,
        }
    }

    /// Binding power, so an emitter parenthesises only where it must. Higher binds tighter.
    pub const fn precedence(self) -> u8 {
        match self {
            Self::Or => 1,
            Self::And => 2,
            Self::Coalesce => 3,
            Self::Equal | Self::NotEqual => 4,
            Self::Less | Self::LessOrEqual | Self::Greater | Self::GreaterOrEqual => 5,
            Self::Add | Self::Subtract => 6,
            Self::Multiply | Self::Divide | Self::Remainder => 7,
        }
    }
}

/// A call Weft knows how to write on all three platforms.
///
/// The set is closed on purpose: a reader that met `post.body.split(',')` would have to invent a
/// Swift and a Kotlin spelling for it, so instead it says so and names the alternative.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Builtin {
    /// How many items a list holds.
    Count,
    /// Whether a list or text holds nothing.
    IsEmpty,
    /// Text with no leading or trailing spaces.
    Trim,
    /// Text in upper case.
    Uppercase,
    /// Text in lower case.
    Lowercase,
    /// A number rounded to the nearest whole value.
    Round,
    /// The smaller of two numbers.
    Min,
    /// The larger of two numbers.
    Max,
    /// A number held between a lower and an upper bound.
    Clamp,
    /// A number as text.
    Text,
    /// Whether a list holds a value.
    Contains,
    /// A text style at a size the component works out rather than the one its token carries.
    ///
    /// The scale is still the authority: the family, the weight, the line height and the letter
    /// spacing all stay the token's, and only the size is the component's. It is for the one case
    /// a scale cannot answer — letters that have to be a share of something the caller sized, like
    /// the initials on a disc as wide as the face it stands in for.
    At,
}

impl Builtin {
    /// Every call, in the order documentation lists them.
    pub const ALL: [Builtin; 12] = [
        Builtin::Count,
        Builtin::IsEmpty,
        Builtin::Trim,
        Builtin::Uppercase,
        Builtin::Lowercase,
        Builtin::Round,
        Builtin::Min,
        Builtin::Max,
        Builtin::Clamp,
        Builtin::Text,
        Builtin::Contains,
        Builtin::At,
    ];

    /// The name as it is written in a template.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Count => "count",
            Self::IsEmpty => "isEmpty",
            Self::Trim => "trim",
            Self::Uppercase => "uppercase",
            Self::Lowercase => "lowercase",
            Self::Round => "round",
            Self::Min => "min",
            Self::Max => "max",
            Self::Clamp => "clamp",
            Self::Text => "text",
            Self::Contains => "contains",
            Self::At => "at",
        }
    }

    /// How many arguments the call takes, not counting the value it is called on.
    pub const fn arity(self) -> usize {
        match self {
            Self::Clamp => 2,
            Self::Min | Self::Max | Self::Contains | Self::At => 1,
            _ => 0,
        }
    }

    /// Whether the call reads a value, as in `items.count`, rather than taking one.
    pub const fn is_method(self) -> bool {
        true
    }

    /// The call a name stands for.
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|b| b.name() == name)
    }
}

/// Which way a value that moves by itself goes.
///
/// A sweep crossing a block starts over; a dot breathing from full to faint comes back the way it
/// went; a badge arriving pops once and stays. Fading out and snapping back reads as blinking
/// rather than breathing, so which one it is belongs to the component rather than the platform.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Turning {
    /// Round and round, starting over each time.
    #[default]
    Over,
    /// Out and back, for as long as it is drawn.
    Back,
    /// Once, when it arrives, and then still.
    Once,
}

impl Turning {
    /// Whether this is the plain one, which is what a value says when it says nothing.
    pub const fn is_over(&self) -> bool {
        matches!(self, Self::Over)
    }

    /// The name a component calls it by, which is the same word in every language.
    pub const fn written(self) -> &'static str {
        match self {
            Self::Over => "weftLoop",
            Self::Back => "weftSway",
            Self::Once => "weftOnce",
        }
    }
}

/// An expression.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "expr", rename_all = "snake_case")]
pub enum Expr {
    /// Text, already unescaped.
    Text {
        /// The text.
        value: String,
        /// Where it was written.
        #[serde(default, skip_serializing_if = "is_zero")]
        span: Span,
    },
    /// A whole number.
    Int {
        /// The number.
        value: i64,
        /// Where it was written.
        #[serde(default, skip_serializing_if = "is_zero")]
        span: Span,
    },
    /// A fractional number.
    Number {
        /// The number.
        value: f64,
        /// Where it was written.
        #[serde(default, skip_serializing_if = "is_zero")]
        span: Span,
    },
    /// True or false.
    Bool {
        /// The value.
        value: bool,
        /// Where it was written.
        #[serde(default, skip_serializing_if = "is_zero")]
        span: Span,
    },
    /// An absent value.
    Nothing {
        /// Where it was written.
        #[serde(default, skip_serializing_if = "is_zero")]
        span: Span,
    },
    /// A design token.
    Token {
        /// Which token.
        token: TokenRef,
        /// Where it was written.
        #[serde(default, skip_serializing_if = "is_zero")]
        span: Span,
    },
    /// A name, with the properties read from it.
    Ref {
        /// Where the first name comes from.
        #[serde(default)]
        binding: Binding,
        /// The first name, as written.
        name: String,
        /// Properties read from it, in order.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        path: Vec<String>,
        /// Where it was written.
        #[serde(default, skip_serializing_if = "is_zero")]
        span: Span,
    },
    /// An element read out of a list by position.
    Index {
        /// The list.
        list: Box<Expr>,
        /// The position.
        index: Box<Expr>,
        /// Where it was written.
        #[serde(default, skip_serializing_if = "is_zero")]
        span: Span,
    },
    /// One of the calls Weft knows.
    Call {
        /// Which call.
        builtin: Builtin,
        /// The value it is called on.
        receiver: Box<Expr>,
        /// Any further arguments.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        args: Vec<Expr>,
        /// Where it was written.
        #[serde(default, skip_serializing_if = "is_zero")]
        span: Span,
    },
    /// A unary operation.
    Unary {
        /// Which operator.
        op: UnaryOp,
        /// What it applies to.
        operand: Box<Expr>,
        /// Where it was written.
        #[serde(default, skip_serializing_if = "is_zero")]
        span: Span,
    },
    /// A binary operation.
    Binary {
        /// Which operator.
        op: BinaryOp,
        /// The left operand.
        left: Box<Expr>,
        /// The right operand.
        right: Box<Expr>,
        /// Where it was written.
        #[serde(default, skip_serializing_if = "is_zero")]
        span: Span,
    },
    /// A translated string, by the key the app's own catalogue holds it under.
    ///
    /// Every client already has the same `t(key)` and `t(key, holes)`, so this is one node that
    /// each target writes as the call it already makes. The key is never translated by Weft: the
    /// catalogue is the app's, and so is the language a person is reading in.
    Translation {
        /// The catalogue key, as written.
        key: String,
        /// The values filling the holes the phrase names, by hole name.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        holes: Vec<(String, Expr)>,
        /// Where it was written.
        #[serde(default, skip_serializing_if = "is_zero")]
        span: Span,
    },
    /// The room the device itself takes at an edge of the screen: the notch and the status bar at
    /// the top, the home indicator at the bottom. A component that runs to the edge of a phone
    /// needs it, and only the platform knows it, so Weft names it and each platform answers.
    Inset {
        /// Which edge: `top` or `bottom`.
        edge: String,
        /// Where it was written.
        #[serde(default, skip_serializing_if = "is_zero")]
        span: Span,
    },
    /// A value that travels from nothing to one over a length of time and begins again, for as
    /// long as the element is drawn.
    ///
    /// A loading sweep, a pulsing dot and a breathing badge are the same thing: one number going
    /// round, with the arrangement reading it. Weft carries motion, so Weft carries the loop, and
    /// a person who asked for less movement is given the value at rest instead.
    Turn {
        /// How long one turn takes.
        duration: Box<Expr>,
        /// Which way it turns: round and round, out and back, or once and done.
        #[serde(default, skip_serializing_if = "Turning::is_over")]
        turning: Turning,
        /// How long it waits before it starts, where it waits at all.
        ///
        /// Five bars breathing in lockstep read as one bar; the same five started a moment apart
        /// read as sound. Every platform can hold a turn back, so Weft says how long rather than
        /// leaving each platform to desynchronise them its own way.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        after: Option<Box<Expr>>,
        /// How far into its own turn it starts, as a share of that turn.
        ///
        /// Three rings leaving a person in turn wait a third of a cycle each, and a cycle that is
        /// retuned has to carry its stagger with it. A share has no units, so every platform works
        /// the wait out in its own — seconds, whole milliseconds, a custom property read back —
        /// and a duration is never multiplied where only two of the three could do it.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        share: Option<Box<Expr>>,
        /// What it runs on: what has to become true, where it waits on something at all.
        ///
        /// A beat that names nothing runs when the component arrives. A beat that names something
        /// runs each time that becomes true and at no other moment: not while it stays true, not
        /// when it goes false, and not when the component arrives with it already true. A gauge
        /// that pops the moment a caption runs past its limit is exactly this, and without it a
        /// component could only say "when I arrive" and then not say the one thing it meant.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        on: Option<Box<Expr>>,
        /// Where it was written.
        #[serde(default, skip_serializing_if = "is_zero")]
        span: Span,
    },
    /// Whether the person using the device asked for less movement. Weft carries motion, so Weft
    /// carries the one setting that governs it: a component reads it by name and each platform
    /// answers from its own accessibility settings.
    StillPreferred {
        /// Where it was written.
        #[serde(default, skip_serializing_if = "is_zero")]
        span: Span,
    },
    /// A list written out: usually empty, which is what a prop a caller may leave out holds when
    /// what it holds is a list of things.
    List {
        /// What is in it, in order.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        items: Vec<Expr>,
        /// Where it was written.
        #[serde(default, skip_serializing_if = "is_zero")]
        span: Span,
    },
    /// A run of whole numbers, counted from one bound up to but not including the other: the
    /// three places a stage keeps, the nine tiles a waiting grid draws. A list of nothing but its
    /// own positions, which every platform has its own way of walking.
    Range {
        /// Where it starts.
        start: Box<Expr>,
        /// Where it stops, which is not drawn.
        end: Box<Expr>,
        /// Where it was written.
        #[serde(default, skip_serializing_if = "is_zero")]
        span: Span,
    },
    /// A name from a fixed set, written where a value goes: a weight, an alignment, an image's
    /// fit. A keyword is not a value a client can compute with — each platform spells it its own
    /// way — but it can be chosen between, which is what a conditional over two of them is.
    Keyword {
        /// The name, in Weft's own spelling.
        keyword: String,
        /// Where it was written.
        #[serde(default, skip_serializing_if = "is_zero")]
        span: Span,
    },
    /// A choice between two values.
    Conditional {
        /// The condition.
        condition: Box<Expr>,
        /// The value when the condition holds.
        then: Box<Expr>,
        /// The value when it does not.
        otherwise: Box<Expr>,
        /// Where it was written.
        #[serde(default, skip_serializing_if = "is_zero")]
        span: Span,
    },
}

fn is_zero(span: &Span) -> bool {
    *span == Span::ZERO
}

impl Expr {
    /// A negated expression, with a negated literal folded into the literal it is.
    ///
    /// None of these languages writes a negative literal the same way — JavaScript has none at
    /// all, and reads `-10` as an operation on `10` — so folding it is what lets a component say
    /// the same thing in all three. A number is one number, not a sum.
    pub fn negated(operand: Self, span: Span) -> Self {
        match operand {
            Self::Int { value, .. } => Self::Int {
                value: -value,
                span,
            },
            Self::Number { value, .. } => Self::Number {
                value: -value,
                span,
            },
            operand => Self::Unary {
                op: UnaryOp::Negate,
                operand: Box::new(operand),
                span,
            },
        }
    }

    /// A comparison, with the one fold every platform agrees on.
    ///
    /// Counting a thing and comparing the count to nothing is asking whether it is empty, which
    /// every language spells with a word of its own — and each one's linter says so. A component
    /// writing `words.length !== 0` in Vue read back as a count compared to zero, and the Swift
    /// that came out of it was a lint failure rather than a view.
    pub fn compared(op: BinaryOp, left: Self, right: Self, span: Span) -> Self {
        if let Some(folded) = Self::emptiness(op, &left, &right, span) {
            return folded;
        }
        if let Some(folded) = Self::emptiness(op.flipped(), &right, &left, span) {
            return folded;
        }
        Self::Binary {
            op,
            left: Box::new(left),
            right: Box::new(right),
            span,
        }
    }

    /// `count(x) == 0` is `isEmpty(x)`, and `!= 0` and `> 0` are its negation.
    fn emptiness(op: BinaryOp, left: &Self, right: &Self, span: Span) -> Option<Self> {
        let Self::Call {
            builtin: Builtin::Count,
            receiver,
            ..
        } = left
        else {
            return None;
        };
        if !matches!(right, Self::Int { value: 0, .. }) {
            return None;
        }
        let empty = Self::Call {
            builtin: Builtin::IsEmpty,
            receiver: receiver.clone(),
            args: Vec::new(),
            span,
        };
        match op {
            BinaryOp::Equal | BinaryOp::LessOrEqual => Some(empty),
            BinaryOp::NotEqual | BinaryOp::Greater => Some(Self::Unary {
                op: UnaryOp::Not,
                operand: Box::new(empty),
                span,
            }),
            _ => None,
        }
    }

    /// A reference to a bare name.
    pub fn name(name: impl Into<String>, span: Span) -> Self {
        Self::bound(name, Binding::Unresolved, span)
    }

    /// A reference to one name whose origin is already known.
    pub fn bound(name: impl Into<String>, binding: Binding, span: Span) -> Self {
        Self::Ref {
            binding,
            name: name.into(),
            path: Vec::new(),
            span,
        }
    }

    /// Whether the expression certainly holds text, whatever it was built from.
    ///
    /// Text drawn on its own needs no interpolation around it, and an emitter can only leave the
    /// interpolation off when it is sure: a number interpolated is formatted, a number written
    /// bare is a type error.
    pub fn is_text(&self) -> bool {
        match self {
            Self::Text { .. } | Self::Translation { .. } => true,
            Self::Call { builtin, .. } => matches!(
                builtin,
                Builtin::Trim | Builtin::Uppercase | Builtin::Lowercase | Builtin::Text
            ),
            Self::Conditional {
                then, otherwise, ..
            } => then.is_text() && otherwise.is_text(),
            Self::Binary {
                op: BinaryOp::Coalesce,
                left,
                right,
                ..
            } => left.is_text() && right.is_text(),
            _ => false,
        }
    }

    /// Where the expression was written.
    pub fn span(&self) -> Span {
        match self {
            Self::Text { span, .. }
            | Self::Int { span, .. }
            | Self::Number { span, .. }
            | Self::Bool { span, .. }
            | Self::Nothing { span }
            | Self::Token { span, .. }
            | Self::Ref { span, .. }
            | Self::Index { span, .. }
            | Self::Call { span, .. }
            | Self::Unary { span, .. }
            | Self::Binary { span, .. }
            | Self::Translation { span, .. }
            | Self::Keyword { span, .. }
            | Self::Range { span, .. }
            | Self::List { span, .. }
            | Self::Inset { span, .. }
            | Self::StillPreferred { span, .. }
            | Self::Turn { span, .. }
            | Self::Conditional { span, .. } => *span,
        }
    }

    /// Whether the expression is a literal an emitter can fold at compile time.
    pub fn is_literal(&self) -> bool {
        matches!(
            self,
            Self::Text { .. }
                | Self::Int { .. }
                | Self::Number { .. }
                | Self::Bool { .. }
                | Self::Nothing { .. }
        )
    }

    /// Binding power, so an emitter parenthesises only where it must.
    pub fn precedence(&self) -> u8 {
        match self {
            Self::Conditional { .. } => 0,
            Self::Binary { op, .. } => op.precedence(),
            Self::Unary { .. } => 8,
            _ => 9,
        }
    }

    /// Every reference the expression reads, in order, so the check pass can resolve them.
    pub fn references(&self) -> Vec<&Expr> {
        let mut found = Vec::new();
        self.visit(&mut |e| {
            if matches!(e, Self::Ref { .. }) {
                found.push(e);
            }
        });
        found
    }

    /// Every token the expression names.
    pub fn tokens(&self) -> Vec<&TokenRef> {
        let mut found = Vec::new();
        self.visit(&mut |e| {
            if let Self::Token { token, .. } = e {
                found.push(token);
            }
        });
        found
    }

    /// Call `f` on this expression and every expression inside it, outermost first.
    pub fn visit<'a>(&'a self, f: &mut impl FnMut(&'a Expr)) {
        f(self);
        match self {
            Self::Index { list, index, .. } => {
                list.visit(f);
                index.visit(f);
            }
            Self::Call { receiver, args, .. } => {
                receiver.visit(f);
                for arg in args {
                    arg.visit(f);
                }
            }
            Self::Unary { operand, .. } => operand.visit(f),
            Self::Translation { holes, .. } => {
                for (_, value) in holes {
                    value.visit(f);
                }
            }
            Self::Binary { left, right, .. } => {
                left.visit(f);
                right.visit(f);
            }
            Self::Conditional {
                condition,
                then,
                otherwise,
                ..
            } => {
                condition.visit(f);
                then.visit(f);
                otherwise.visit(f);
            }
            // A turn names its duration, and may name a wait, a share and a trigger: each is an
            // expression of the component's, checked like any other.
            Self::Turn {
                duration,
                after,
                share,
                on,
                ..
            } => {
                duration.visit(f);
                for inner in [after, share, on].into_iter().flatten() {
                    inner.visit(f);
                }
            }
            _ => {}
        }
    }

    /// Call `f` on every expression inside this one, so a pass can annotate in place.
    pub fn visit_mut(&mut self, f: &mut impl FnMut(&mut Expr)) {
        f(self);
        match self {
            Self::Index { list, index, .. } => {
                list.visit_mut(f);
                index.visit_mut(f);
            }
            Self::Call { receiver, args, .. } => {
                receiver.visit_mut(f);
                for arg in args {
                    arg.visit_mut(f);
                }
            }
            Self::Unary { operand, .. } => operand.visit_mut(f),
            Self::Translation { holes, .. } => {
                for (_, value) in holes {
                    value.visit_mut(f);
                }
            }
            Self::Binary { left, right, .. } => {
                left.visit_mut(f);
                right.visit_mut(f);
            }
            Self::Conditional {
                condition,
                then,
                otherwise,
                ..
            } => {
                condition.visit_mut(f);
                then.visit_mut(f);
                otherwise.visit_mut(f);
            }
            Self::Turn {
                duration,
                after,
                share,
                on,
                ..
            } => {
                duration.visit_mut(f);
                for inner in [after, share, on].into_iter().flatten() {
                    inner.visit_mut(f);
                }
            }
            _ => {}
        }
    }

    /// Whether any reference in the expression is still unresolved.
    pub fn has_unresolved(&self) -> bool {
        self.references().iter().any(|e| {
            matches!(
                e,
                Self::Ref {
                    binding: Binding::Unresolved,
                    ..
                }
            )
        })
    }
}

impl fmt::Display for Expr {
    /// The expression as an author would read it back, used in diagnostics.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Text { value, .. } => write!(f, "'{value}'"),
            Self::Int { value, .. } => write!(f, "{value}"),
            Self::Number { value, .. } => write!(f, "{value}"),
            Self::Bool { value, .. } => write!(f, "{value}"),
            Self::Nothing { .. } => f.write_str("nothing"),
            Self::Keyword { keyword, .. } => write!(f, ".{keyword}"),
            Self::Range { start, end, .. } => write!(f, "{start} ..< {end}"),
            Self::Inset { edge, .. } => {
                let mut name = edge.chars();
                match name.next() {
                    Some(first) => write!(f, "weftSafe{}{}", first.to_uppercase(), name.as_str()),
                    None => f.write_str("weftSafe"),
                }
            }
            Self::StillPreferred { .. } => f.write_str("weftStillPreferred"),
            Self::Turn {
                duration,
                turning,
                after,
                ..
            } => match after {
                Some(after) => write!(f, "{}({duration}, {after})", turning.written()),
                None => write!(f, "{}({duration})", turning.written()),
            },
            Self::List { items, .. } => {
                f.write_str("[")?;
                for (at, item) in items.iter().enumerate() {
                    if at > 0 {
                        f.write_str(", ")?;
                    }
                    write!(f, "{item}")?;
                }
                f.write_str("]")
            }
            Self::Token { token, .. } => write!(f, "{token}"),
            Self::Ref { name, path, .. } => {
                f.write_str(name)?;
                for part in path {
                    write!(f, ".{part}")?;
                }
                Ok(())
            }
            Self::Index { list, index, .. } => write!(f, "{list}[{index}]"),
            Self::Translation { key, holes, .. } => {
                write!(f, "t('{key}'")?;
                for (name, value) in holes {
                    write!(f, ", {name}: {value}")?;
                }
                f.write_str(")")
            }
            Self::Call {
                builtin,
                receiver,
                args,
                ..
            } => {
                write!(f, "{receiver}.{}", builtin.name())?;
                if !args.is_empty() {
                    let written: Vec<String> = args.iter().map(ToString::to_string).collect();
                    write!(f, "({})", written.join(", "))?;
                }
                Ok(())
            }
            Self::Unary { op, operand, .. } => write!(f, "{}{operand}", op.symbol()),
            Self::Binary {
                op, left, right, ..
            } => {
                let symbol = match op {
                    BinaryOp::Add => "+",
                    BinaryOp::Subtract => "-",
                    BinaryOp::Multiply => "*",
                    BinaryOp::Divide => "/",
                    BinaryOp::Remainder => "%",
                    BinaryOp::Equal => "==",
                    BinaryOp::NotEqual => "!=",
                    BinaryOp::Less => "<",
                    BinaryOp::LessOrEqual => "<=",
                    BinaryOp::Greater => ">",
                    BinaryOp::GreaterOrEqual => ">=",
                    BinaryOp::And => "&&",
                    BinaryOp::Or => "||",
                    BinaryOp::Coalesce => "??",
                };
                write!(f, "{left} {symbol} {right}")
            }
            Self::Conditional {
                condition,
                then,
                otherwise,
                ..
            } => {
                write!(f, "{condition} ? {then} : {otherwise}")
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ty::TokenKind;

    fn reference(name: &str, path: &[&str]) -> Expr {
        Expr::Ref {
            binding: Binding::Unresolved,
            name: name.to_owned(),
            path: path.iter().map(|s| (*s).to_owned()).collect(),
            span: Span::ZERO,
        }
    }

    #[test]
    fn reads_back_the_way_it_was_written() {
        let expr = Expr::Conditional {
            condition: Box::new(reference("expanded", &[])),
            then: Box::new(Expr::Nothing { span: Span::ZERO }),
            otherwise: Box::new(Expr::Int {
                value: 3,
                span: Span::ZERO,
            }),
            span: Span::ZERO,
        };
        assert_eq!(expr.to_string(), "expanded ? nothing : 3");
        assert_eq!(
            reference("post", &["author", "name"]).to_string(),
            "post.author.name"
        );
    }

    #[test]
    fn finds_every_reference_and_token() {
        let expr = Expr::Binary {
            op: BinaryOp::Add,
            left: Box::new(reference("post", &["title"])),
            right: Box::new(Expr::Token {
                token: TokenRef::new(TokenKind::Dimension, "md"),
                span: Span::ZERO,
            }),
            span: Span::ZERO,
        };
        assert_eq!(expr.references().len(), 1);
        assert_eq!(expr.tokens()[0].written(), "space.md");
        assert!(expr.has_unresolved());
    }

    #[test]
    fn a_pass_resolves_bindings_in_place() {
        let mut expr = Expr::Unary {
            op: UnaryOp::Not,
            operand: Box::new(reference("canSend", &[])),
            span: Span::ZERO,
        };
        expr.visit_mut(&mut |e| {
            if let Expr::Ref { binding, .. } = e {
                *binding = Binding::Prop;
            }
        });
        assert!(!expr.has_unresolved());
        assert_eq!(expr.to_string(), "!canSend");
    }

    #[test]
    fn precedence_orders_the_operators() {
        assert!(BinaryOp::Multiply.precedence() > BinaryOp::Add.precedence());
        assert!(BinaryOp::Add.precedence() > BinaryOp::Less.precedence());
        assert!(BinaryOp::Less.precedence() > BinaryOp::Equal.precedence());
        assert!(BinaryOp::Equal.precedence() > BinaryOp::And.precedence());
        assert!(BinaryOp::And.precedence() > BinaryOp::Or.precedence());
    }

    #[test]
    fn the_calls_are_a_closed_set() {
        assert_eq!(Builtin::from_name("count"), Some(Builtin::Count));
        assert_eq!(Builtin::from_name("split"), None);
        assert_eq!(Builtin::Clamp.arity(), 2);
        assert_eq!(Builtin::Count.arity(), 0);
    }

    #[test]
    fn literals_are_recognised_for_folding() {
        assert!(
            Expr::Int {
                value: 1,
                span: Span::ZERO
            }
            .is_literal()
        );
        assert!(!reference("post", &[]).is_literal());
    }

    #[test]
    fn round_trips_through_json_without_zero_spans() {
        let expr = reference("post", &["title"]);
        let text = serde_json::to_string(&expr).unwrap();
        assert!(!text.contains("span"), "{text}");
        let back: Expr = serde_json::from_str(&text).unwrap();
        assert_eq!(expr, back);
    }
}
