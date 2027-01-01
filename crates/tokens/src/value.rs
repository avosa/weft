//! Token values: colours, lengths, text styles and durations, in the units every emitter writes.

use std::fmt;

use ir::TokenKind;
use serde::{Deserialize, Serialize};

/// A colour, kept as eight-bit channels with an alpha, which every platform can write exactly.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Color {
    /// Red, 0 to 255.
    pub red: u8,
    /// Green, 0 to 255.
    pub green: u8,
    /// Blue, 0 to 255.
    pub blue: u8,
    /// Opacity, 0 to 255.
    pub alpha: u8,
}

impl Color {
    /// An opaque colour.
    pub const fn rgb(red: u8, green: u8, blue: u8) -> Self {
        Self {
            red,
            green,
            blue,
            alpha: 255,
        }
    }

    /// Whether the colour is fully opaque.
    pub const fn is_opaque(self) -> bool {
        self.alpha == 255
    }

    /// The colour as `#rrggbb`, or `#rrggbbaa` when it is not opaque.
    pub fn hex(self) -> String {
        if self.is_opaque() {
            format!("#{:02x}{:02x}{:02x}", self.red, self.green, self.blue)
        } else {
            format!(
                "#{:02x}{:02x}{:02x}{:02x}",
                self.red, self.green, self.blue, self.alpha
            )
        }
    }

    /// Each channel as a fraction of one, which is what `SwiftUI` and Compose take.
    pub fn components(self) -> [f64; 4] {
        [
            f64::from(self.red) / 255.0,
            f64::from(self.green) / 255.0,
            f64::from(self.blue) / 255.0,
            f64::from(self.alpha) / 255.0,
        ]
    }

    /// Relative luminance, used to tell a light palette from a dark one.
    pub fn luminance(self) -> f64 {
        let channel = |value: u8| {
            let v = f64::from(value) / 255.0;
            if v <= 0.040_45 {
                v / 12.92
            } else {
                ((v + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * channel(self.red) + 0.7152 * channel(self.green) + 0.0722 * channel(self.blue)
    }

    /// Read `#rgb`, `#rgba`, `#rrggbb` or `#rrggbbaa`.
    pub fn parse_hex(text: &str) -> Option<Self> {
        let digits = text.strip_prefix('#')?;
        if !digits.chars().all(|c| c.is_ascii_hexdigit()) {
            return None;
        }
        let pair = |i: usize| u8::from_str_radix(&digits[i..=i + 1], 16).ok();
        let single = |i: usize| u8::from_str_radix(&digits[i..=i], 16).ok().map(|v| v * 17);
        match digits.len() {
            3 => Some(Self {
                red: single(0)?,
                green: single(1)?,
                blue: single(2)?,
                alpha: 255,
            }),
            4 => Some(Self {
                red: single(0)?,
                green: single(1)?,
                blue: single(2)?,
                alpha: single(3)?,
            }),
            6 => Some(Self {
                red: pair(0)?,
                green: pair(2)?,
                blue: pair(4)?,
                alpha: 255,
            }),
            8 => Some(Self {
                red: pair(0)?,
                green: pair(2)?,
                blue: pair(4)?,
                alpha: pair(6)?,
            }),
            _ => None,
        }
    }

    /// A colour from fractions of one, as the DTCG object form writes them.
    pub fn from_components(components: [f64; 3], alpha: f64) -> Self {
        let channel = |v: f64| {
            // Round rather than truncate, so 0.5 lands on 128 and a round trip through hex holds.
            #[expect(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                reason = "clamped to 0..=255 before the cast"
            )]
            {
                (v.clamp(0.0, 1.0) * 255.0).round() as u8
            }
        };
        Self {
            red: channel(components[0]),
            green: channel(components[1]),
            blue: channel(components[2]),
            alpha: channel(alpha),
        }
    }
}

impl fmt::Display for Color {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.hex())
    }
}

/// How heavy a text style is, in the hundreds every platform maps to its own name.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct FontWeight(pub u16);

impl FontWeight {
    /// The regular weight, used when a style does not say.
    pub const REGULAR: Self = Self(400);

    /// The weight a DTCG name stands for.
    pub fn from_name(name: &str) -> Option<Self> {
        let weight = match name.to_ascii_lowercase().replace([' ', '-'], "").as_str() {
            "thin" | "hairline" => 100,
            "extralight" | "ultralight" => 200,
            "light" => 300,
            "normal" | "regular" | "book" => 400,
            "medium" => 500,
            "semibold" | "demibold" => 600,
            "bold" => 700,
            "extrabold" | "ultrabold" => 800,
            "black" | "heavy" => 900,
            _ => return None,
        };
        Some(Self(weight))
    }

    /// The name this weight is closest to, which is what Compose and the web take.
    pub fn name(self) -> &'static str {
        match self.0 {
            0..=149 => "thin",
            150..=249 => "extralight",
            250..=349 => "light",
            350..=449 => "regular",
            450..=549 => "medium",
            550..=649 => "semibold",
            650..=749 => "bold",
            750..=849 => "extrabold",
            _ => "black",
        }
    }
}

/// A fill that runs between colours.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Gradient {
    /// Which way it runs.
    pub direction: Direction,
    /// The colours it runs between, in order, each with where it sits from 0 to 1.
    pub stops: Vec<Stop>,
}

/// One colour in a gradient, and where it sits.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Stop {
    /// The colour.
    pub color: Color,
    /// Where it sits, from 0 at the start to 1 at the end.
    pub position: f64,
}

/// Which way a gradient runs. Three, because a design system needs the ones a reader can name and
/// every platform spells each of them its own way.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Direction {
    /// Top to bottom.
    Down,
    /// Leading edge to trailing edge, mirrored in a right-to-left layout.
    Across,
    /// Top leading corner to bottom trailing corner.
    Diagonal,
}

/// A complete text style.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Typography {
    /// The families to try, in order. Empty means the platform's own system font.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub families: Vec<String>,
    /// The size, in density-independent units.
    pub size: f64,
    /// How heavy it is.
    pub weight: FontWeight,
    /// The distance between baselines, in density-independent units.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line_height: Option<f64>,
    /// Extra space between characters, in density-independent units.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub letter_spacing: Option<f64>,
}

impl Typography {
    /// A style at `size` in the regular weight, on the platform's own system font.
    pub fn system(size: f64) -> Self {
        Self {
            families: Vec::new(),
            size,
            weight: FontWeight::REGULAR,
            line_height: None,
            letter_spacing: None,
        }
    }

    /// Whether the style leaves the font to the platform, which is what keeps text native.
    pub fn uses_system_font(&self) -> bool {
        self.families.is_empty()
    }
}

/// A resolved token value.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "token", rename_all = "snake_case")]
pub enum TokenValue {
    /// A colour.
    Color {
        /// The colour.
        color: Color,
    },
    /// A length, in density-independent units.
    Dimension {
        /// The length.
        value: f64,
    },
    /// A text style.
    Typography {
        /// The style.
        #[serde(flatten)]
        typography: Box<Typography>,
    },
    /// A length of time, in milliseconds.
    Duration {
        /// The length, in milliseconds.
        milliseconds: f64,
    },
    /// A plain number.
    Number {
        /// The number.
        value: f64,
    },
    /// A fill that runs between colours.
    Gradient {
        /// The fill.
        #[serde(flatten)]
        gradient: Box<Gradient>,
    },
    /// The curve a change follows, as the four numbers of a cubic bézier.
    Curve {
        /// The two control points, in the order a bézier is written: x1, y1, x2, y2.
        points: [f64; 4],
    },
}

impl TokenValue {
    /// The group this value belongs to.
    pub fn kind(&self) -> TokenKind {
        match self {
            Self::Color { .. } => TokenKind::Color,
            Self::Dimension { .. } => TokenKind::Dimension,
            Self::Typography { .. } => TokenKind::Typography,
            Self::Duration { .. } => TokenKind::Duration,
            Self::Number { .. } => TokenKind::Number,
            Self::Gradient { .. } => TokenKind::Gradient,
            Self::Curve { .. } => TokenKind::Curve,
        }
    }

    /// Whether this value can be used where a token of `kind` is wanted.
    ///
    /// A radius is a dimension, so a dimension token fits a radius property and the other way
    /// round; nothing else crosses groups.
    pub fn fits(&self, kind: TokenKind) -> bool {
        self.kind() == kind
            || matches!(
                (self.kind(), kind),
                (TokenKind::Dimension, TokenKind::Radius)
                    | (TokenKind::Radius, TokenKind::Dimension)
            )
    }

    /// The colour, when the value is one.
    pub fn color(&self) -> Option<Color> {
        match self {
            Self::Color { color } => Some(*color),
            _ => None,
        }
    }

    /// The length, when the value is one.
    pub fn dimension(&self) -> Option<f64> {
        match self {
            Self::Dimension { value } => Some(*value),
            _ => None,
        }
    }

    /// The text style, when the value is one.
    pub fn typography(&self) -> Option<&Typography> {
        match self {
            Self::Typography { typography } => Some(typography),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_every_hex_spelling() {
        assert_eq!(Color::parse_hex("#fff"), Some(Color::rgb(255, 255, 255)));
        assert_eq!(
            Color::parse_hex("#1c1c1e"),
            Some(Color::rgb(0x1c, 0x1c, 0x1e))
        );
        assert_eq!(
            Color::parse_hex("#1c1c1e80"),
            Some(Color {
                red: 0x1c,
                green: 0x1c,
                blue: 0x1e,
                alpha: 0x80
            })
        );
        assert_eq!(
            Color::parse_hex("#f008"),
            Some(Color {
                red: 255,
                green: 0,
                blue: 0,
                alpha: 0x88
            })
        );
        assert_eq!(Color::parse_hex("1c1c1e"), None);
        assert_eq!(Color::parse_hex("#12345"), None);
        assert_eq!(Color::parse_hex("#ggg"), None);
    }

    #[test]
    fn hex_round_trips() {
        for text in ["#000000", "#ffffff", "#1c1c1e", "#1c1c1e80"] {
            assert_eq!(Color::parse_hex(text).unwrap().hex(), text);
        }
    }

    #[test]
    fn reads_the_dtcg_object_form() {
        let colour = Color::from_components([1.0, 0.0, 0.5], 1.0);
        assert_eq!(colour, Color::rgb(255, 0, 128));
        assert_eq!(
            Color::from_components([2.0, -1.0, 0.0], 1.0),
            Color::rgb(255, 0, 0)
        );
    }

    #[test]
    fn luminance_tells_light_from_dark() {
        assert!(Color::rgb(255, 255, 255).luminance() > 0.9);
        assert!(Color::rgb(0, 0, 0).luminance() < 0.1);
        assert!(Color::rgb(28, 28, 30).luminance() < Color::rgb(242, 242, 247).luminance());
    }

    #[test]
    fn components_are_fractions_of_one() {
        let [r, g, b, a] = Color::rgb(255, 0, 0).components();
        assert!((r - 1.0).abs() < f64::EPSILON);
        assert!(g.abs() < f64::EPSILON);
        assert!(b.abs() < f64::EPSILON);
        assert!((a - 1.0).abs() < f64::EPSILON);
    }

    #[test]
    fn weights_read_both_ways() {
        assert_eq!(FontWeight::from_name("semibold"), Some(FontWeight(600)));
        assert_eq!(FontWeight::from_name("Semi Bold"), Some(FontWeight(600)));
        assert_eq!(FontWeight::from_name("extra-light"), Some(FontWeight(200)));
        assert_eq!(FontWeight::from_name("chunky"), None);
        assert_eq!(FontWeight(600).name(), "semibold");
        assert_eq!(FontWeight(400).name(), "regular");
        assert_eq!(FontWeight(950).name(), "black");
    }

    #[test]
    fn a_radius_and_a_dimension_fit_each_other_and_nothing_else() {
        let dimension = TokenValue::Dimension { value: 12.0 };
        assert!(dimension.fits(TokenKind::Dimension));
        assert!(dimension.fits(TokenKind::Radius));
        assert!(!dimension.fits(TokenKind::Color));
        let colour = TokenValue::Color {
            color: Color::rgb(0, 0, 0),
        };
        assert!(colour.fits(TokenKind::Color));
        assert!(!colour.fits(TokenKind::Dimension));
    }

    #[test]
    fn a_style_with_no_family_keeps_the_platform_font() {
        assert!(Typography::system(17.0).uses_system_font());
        let branded = Typography {
            families: vec!["Inter".into()],
            ..Typography::system(17.0)
        };
        assert!(!branded.uses_system_font());
    }

    #[test]
    fn round_trips_through_json() {
        let value = TokenValue::Typography {
            typography: Box::new(Typography::system(17.0)),
        };
        let text = serde_json::to_string(&value).unwrap();
        let back: TokenValue = serde_json::from_str(&text).unwrap();
        assert_eq!(value, back);
    }
}
