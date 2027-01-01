//! The types a prop, a piece of local state or an event payload can have.
//!
//! Every type here can be written as a Swift `let`, a Kotlin parameter and a Vue prop at once.
//! Anything that cannot is a compile error that names the alternative.

use std::fmt;

use serde::{Deserialize, Serialize};

/// A token group, which doubles as a type: a spacing property takes a dimension, a background
/// takes a colour, a type style takes a typography token.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TokenKind {
    /// A colour.
    Color,
    /// A length in density-independent units.
    Dimension,
    /// A complete text style: family, size, weight, line height and letter spacing.
    Typography,
    /// A corner radius.
    Radius,
    /// A length of time.
    Duration,
    /// A plain number, such as an opacity or a line count.
    Number,
    /// A fill that runs between colours.
    Gradient,
    /// The curve a change follows, as the four numbers of a cubic bézier.
    Curve,
}

impl TokenKind {
    /// The name this kind is written under where a language has no type for it.
    ///
    /// Every native platform has a type for each of these and TypeScript has none — a colour and
    /// a word are both a string — so a component authored in Vue says which it means, the way a
    /// whole number says `Whole`. Without the name a colour prop read back as a word and lost the
    /// token it defaulted to.
    pub const fn written(self) -> &'static str {
        match self {
            Self::Color => "Colour",
            Self::Dimension => "Length",
            Self::Typography => "TypeStyle",
            Self::Radius => "Corner",
            Self::Duration => "Duration",
            Self::Number => "number",
            Self::Gradient => "Gradient",
            Self::Curve => "Curve",
        }
    }

    /// The Swift type this kind is declared as.
    ///
    /// `SwiftUI` has a type for a colour and Weft writes one for a text style; the rest are a
    /// measurement or a fill, and each gets a name of its own rather than the `CGFloat` they all
    /// are underneath — a name the group it belongs to does not already have, which is why a
    /// length of time is seconds here and a fill is a fill. One spelling per kind is what lets a prop read back as the kind it was: a
    /// `Length` declared as a bare `CGFloat` came back a plain number.
    pub const fn in_swift(self) -> &'static str {
        match self {
            Self::Color => "Color",
            Self::Typography => "WeftTextStyle",
            Self::Dimension => "WeftLength",
            Self::Radius => "WeftCorner",
            Self::Duration => "WeftSeconds",
            Self::Gradient => "WeftFill",
            Self::Curve => "WeftBezier",
            Self::Number => "Double",
        }
    }

    /// The Kotlin type this kind is declared as.
    pub const fn in_kotlin(self) -> &'static str {
        match self {
            Self::Color => "Color",
            Self::Typography => "TextStyle",
            Self::Dimension => "Dp",
            Self::Radius => "WeftCorner",
            Self::Duration => "WeftMillis",
            Self::Gradient => "WeftFill",
            Self::Curve => "Easing",
            Self::Number => "Double",
        }
    }

    /// What Kotlin has to import to name the type, where it is not Kotlin's own and not one Weft
    /// writes into the same package.
    ///
    /// A prop of this kind names the type whether or not the body mentions one, so the import
    /// follows the kind rather than the body.
    pub const fn kotlin_import(self) -> Option<&'static str> {
        match self {
            Self::Color => Some("androidx.compose.ui.graphics.Color"),
            Self::Typography => Some("androidx.compose.ui.text.TextStyle"),
            Self::Dimension => Some("androidx.compose.ui.unit.Dp"),
            Self::Curve => Some("androidx.compose.animation.core.Easing"),
            // A corner, a length of time and a fill are Weft's own, written beside the component.
            Self::Radius | Self::Duration | Self::Gradient | Self::Number => None,
        }
    }

    /// Every group, in the order documentation lists them.
    pub const ALL: [TokenKind; 8] = [
        TokenKind::Color,
        TokenKind::Dimension,
        TokenKind::Typography,
        TokenKind::Radius,
        TokenKind::Duration,
        TokenKind::Number,
        TokenKind::Gradient,
        TokenKind::Curve,
    ];

    /// The prefix a token of this group is written with, such as `space` in `space.md`.
    pub const fn prefix(self) -> &'static str {
        match self {
            Self::Color => "color",
            Self::Dimension => "space",
            Self::Typography => "type",
            Self::Radius => "radius",
            Self::Duration => "duration",
            Self::Number => "number",
            Self::Gradient => "gradient",
            Self::Curve => "curve",
        }
    }

    /// The DTCG `$type` this group reads from a token file.
    pub const fn dtcg_type(self) -> &'static str {
        match self {
            Self::Color => "color",
            Self::Dimension | Self::Radius => "dimension",
            Self::Typography => "typography",
            Self::Duration => "duration",
            Self::Number => "number",
            Self::Gradient => "gradient",
            Self::Curve => "cubicBezier",
        }
    }

    /// The group a prefix names.
    pub fn from_prefix(prefix: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|k| k.prefix() == prefix)
    }
}

impl fmt::Display for TokenKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.prefix())
    }
}

/// A named token, such as `space.md`.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct TokenRef {
    /// The group the token belongs to.
    pub kind: TokenKind,
    /// The name inside the group, including any nesting, such as `brand.primary`.
    pub name: String,
}

impl TokenRef {
    /// A reference to `kind.name`.
    pub fn new(kind: TokenKind, name: impl Into<String>) -> Self {
        Self {
            kind,
            name: name.into(),
        }
    }

    /// The reference as it is written in a template, such as `color.surface`.
    pub fn written(&self) -> String {
        format!("{}.{}", self.kind.prefix(), self.name)
    }

    /// Read `color.surface` into a reference, if the prefix names a group.
    pub fn parse(written: &str) -> Option<Self> {
        let (prefix, name) = written.split_once('.')?;
        if name.is_empty() {
            return None;
        }
        TokenKind::from_prefix(prefix).map(|kind| Self::new(kind, name))
    }
}

impl fmt::Display for TokenRef {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.written())
    }
}

/// The type of a value crossing the boundary between Weft and native code.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Type {
    /// Text.
    Text,
    /// A whole number.
    Int,
    /// A fractional number.
    Number,
    /// True or false.
    Bool,
    /// One of a fixed set of names, written as a union of string literals.
    Enum {
        /// The allowed names, in the order they were written.
        cases: Vec<String>,
    },
    /// A model type imported from the app, passed through untouched.
    Model {
        /// The type's name.
        name: String,
        /// The module it is imported from, as written in the source.
        module: String,
    },
    /// A design token of one group.
    Token {
        /// Which group.
        kind: TokenKind,
    },
    /// A list of values.
    List {
        /// The element type.
        of: Box<Type>,
    },
    /// A value that may be absent.
    Optional {
        /// The type when present.
        of: Box<Type>,
    },
    /// A callback the host implements.
    Callback {
        /// The parameter types, in order.
        params: Vec<Type>,
    },
}

impl Type {
    /// A list of `of`.
    pub fn list(of: Type) -> Self {
        Self::List { of: Box::new(of) }
    }

    /// `of`, or absent.
    pub fn optional(of: Type) -> Self {
        match of {
            // Wrapping twice would generate `String??` on iOS, which no author means.
            Self::Optional { .. } => of,
            other => Self::Optional {
                of: Box::new(other),
            },
        }
    }

    /// Whether the type holds text, whether or not it may be absent.
    pub fn holds_text(&self) -> bool {
        match self {
            Self::Text => true,
            Self::Optional { of } => of.holds_text(),
            _ => false,
        }
    }

    /// Whether a value of this type may be absent.
    pub fn is_optional(&self) -> bool {
        matches!(self, Self::Optional { .. })
    }

    /// The type inside an `Optional`, or this type unchanged.
    pub fn unwrapped(&self) -> &Type {
        match self {
            Self::Optional { of } => of.unwrapped(),
            other => other,
        }
    }

    /// Whether a `ref` may hold this type. Local state is a single scalar on every platform.
    pub fn is_state_safe(&self) -> bool {
        matches!(
            self.unwrapped(),
            Self::Text | Self::Int | Self::Number | Self::Bool | Self::Enum { .. }
        )
    }

    /// Whether this type reads as a condition without a comparison.
    pub fn is_truthy(&self) -> bool {
        matches!(self.unwrapped(), Self::Bool)
    }

    /// Every model type this type mentions, so an emitter knows what to import.
    pub fn models(&self) -> Vec<&str> {
        let mut found = Vec::new();
        self.collect_models(&mut found);
        found
    }

    fn collect_models<'a>(&'a self, found: &mut Vec<&'a str>) {
        match self {
            Self::Model { name, .. } => found.push(name),
            Self::List { of } | Self::Optional { of } => of.collect_models(found),
            Self::Callback { params } => {
                for param in params {
                    param.collect_models(found);
                }
            }
            _ => {}
        }
    }

    /// The type as a developer wrote it, for diagnostics.
    pub fn written(&self) -> String {
        match self {
            Self::Text => "text".to_owned(),
            Self::Int => "int".to_owned(),
            Self::Number => "number".to_owned(),
            Self::Bool => "bool".to_owned(),
            Self::Enum { cases } => cases
                .iter()
                .map(|c| format!("'{c}'"))
                .collect::<Vec<_>>()
                .join(" | "),
            Self::Model { name, .. } => name.clone(),
            Self::Token { kind } => kind.prefix().to_owned(),
            Self::List { of } => format!("{}[]", of.written()),
            Self::Optional { of } => format!("{}?", of.written()),
            Self::Callback { params } => format!(
                "({}) => void",
                params
                    .iter()
                    .map(Type::written)
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
        }
    }
}

impl fmt::Display for Type {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.written())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_a_token_reference_as_it_is_written() {
        let token = TokenRef::parse("color.surface").unwrap();
        assert_eq!(token.kind, TokenKind::Color);
        assert_eq!(token.name, "surface");
        assert_eq!(token.written(), "color.surface");
        assert_eq!(TokenRef::parse("space.lg.inner").unwrap().name, "lg.inner");
        assert_eq!(TokenRef::parse("padding.md"), None);
        assert_eq!(TokenRef::parse("color."), None);
        assert_eq!(TokenRef::parse("surface"), None);
    }

    #[test]
    fn radius_and_spacing_both_read_dimensions() {
        assert_eq!(TokenKind::Radius.dtcg_type(), "dimension");
        assert_eq!(TokenKind::Dimension.dtcg_type(), "dimension");
        assert_eq!(TokenKind::Typography.dtcg_type(), "typography");
    }

    #[test]
    fn optional_never_nests() {
        let once = Type::optional(Type::Text);
        let twice = Type::optional(once.clone());
        assert_eq!(once, twice);
        assert_eq!(twice.written(), "text?");
        assert_eq!(twice.unwrapped(), &Type::Text);
    }

    #[test]
    fn state_holds_scalars_only() {
        assert!(Type::Bool.is_state_safe());
        assert!(Type::optional(Type::Text).is_state_safe());
        assert!(
            Type::Enum {
                cases: vec!["small".into(), "large".into()]
            }
            .is_state_safe()
        );
        assert!(!Type::list(Type::Text).is_state_safe());
        assert!(
            !Type::Model {
                name: "Post".into(),
                module: "@app/models".into()
            }
            .is_state_safe()
        );
    }

    #[test]
    fn finds_every_model_an_emitter_has_to_import() {
        let ty = Type::list(Type::optional(Type::Model {
            name: "Post".into(),
            module: "@app/models".into(),
        }));
        assert_eq!(ty.models(), vec!["Post"]);
        let callback = Type::Callback {
            params: vec![Type::Model {
                name: "Author".into(),
                module: "@app/models".into(),
            }],
        };
        assert_eq!(callback.models(), vec!["Author"]);
        assert_eq!(Type::Text.models(), Vec::<&str>::new());
    }

    #[test]
    fn writes_types_the_way_an_author_reads_them() {
        assert_eq!(Type::list(Type::Int).written(), "int[]");
        assert_eq!(
            Type::Enum {
                cases: vec!["small".into(), "large".into()]
            }
            .written(),
            "'small' | 'large'"
        );
        assert_eq!(
            Type::Callback {
                params: vec![Type::Text]
            }
            .written(),
            "(text) => void"
        );
    }

    #[test]
    fn round_trips_through_json() {
        let ty = Type::list(Type::Token {
            kind: TokenKind::Color,
        });
        let text = serde_json::to_string(&ty).unwrap();
        let back: Type = serde_json::from_str(&text).unwrap();
        assert_eq!(ty, back);
    }
}
