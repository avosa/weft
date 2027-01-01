//! Reading the token set the way an emitter needs it: a name per platform, and a value per
//! width class and appearance.

use ir::{Theme, TokenKind, TokenRef, WidthClass};
use tokens::{Color, TokenSet, TokenValue, Typography};

/// The name a token has in generated code, in the spelling each language uses.
///
/// `space.md` becomes `Space.md` on iOS, `Space.md` on Android and `--weft-space-md` on web, so
/// a designer renaming a token renames it everywhere at once.
pub struct TokenNames;

impl TokenNames {
    /// The enum or object a group becomes, such as `WeftSpace`.
    ///
    /// Every group carries the prefix, because `Color` and `Type` are names the platforms use
    /// themselves and a generated enum must never shadow one.
    pub fn group(kind: TokenKind) -> String {
        format!("Weft{}", crate::writer::upper_camel(kind.prefix()))
    }

    /// The member a token becomes, such as `brandPrimary` from `brand.primary`.
    pub fn member(token: &TokenRef) -> String {
        crate::writer::camel_from_kebab(&token.name.replace('.', "-"))
    }

    /// The whole reference, such as `Space.md`.
    pub fn qualified(token: &TokenRef) -> String {
        format!("{}.{}", Self::group(token.kind), Self::member(token))
    }

    /// The custom property a token becomes on the web, such as `--weft-space-md`.
    pub fn custom_property(token: &TokenRef) -> String {
        format!(
            "--weft-{}-{}",
            token.kind.prefix(),
            token.name.replace('.', "-")
        )
    }
}

/// Whether a token holds a different value at some width class.
///
/// A token that varies is generated as a function of the width class rather than a constant, and
/// a component that uses one therefore has to read the width, which is what keeps the two in
/// step.
pub fn varies_by_width(tokens: &TokenSet, token: &TokenRef) -> bool {
    tokens
        .iter()
        .find(|(declared, _)| *declared == token)
        .is_some_and(|(_, responsive)| !responsive.is_uniform())
}

/// Every token in a component's tree that varies by width class.
pub fn varying_tokens(tokens: &TokenSet, component: &ir::Component) -> Vec<TokenRef> {
    let mut found: Vec<TokenRef> = Vec::new();
    let mut note = |token: &TokenRef| {
        if varies_by_width(tokens, token) && !found.contains(token) {
            found.push(token.clone());
        }
    };
    component.body.visit(&mut |node| {
        if let ir::Node::Element { element } = node {
            for attribute in &element.attributes {
                for (_, value) in attribute.value.entries() {
                    if let Some(token) = value.token() {
                        note(token);
                    }
                }
            }
            for value in [&element.a11y.label, &element.a11y.hint]
                .into_iter()
                .flatten()
            {
                if let Some(token) = value.token() {
                    note(token);
                }
            }
        }
    });
    found
}

/// A colour's light and dark values, which every platform writes as a pair.
///
/// A token with one value uses it in both appearances, which is right for a pure black and
/// wrong for almost everything else; the token loader is what reports that.
pub fn color_pair(
    tokens: &TokenSet,
    token: &TokenRef,
    class: WidthClass,
) -> Option<(Color, Color)> {
    let light = tokens.get(token, class, Theme::Light)?.color()?;
    let dark = tokens.get(token, class, Theme::Dark)?.color()?;
    Some((light, dark))
}

/// The higher-contrast forms a colour was given, light and dark, each only where the token
/// names one: a colour with none keeps its base, which the platform falls back to itself.
pub fn color_contrast(
    tokens: &TokenSet,
    token: &TokenRef,
    class: WidthClass,
) -> (Option<Color>, Option<Color>) {
    let form = |theme| {
        tokens
            .given(token, class, theme)
            .and_then(TokenValue::color)
    };
    (form(Theme::LightContrast), form(Theme::DarkContrast))
}

/// A length at one width class, in density-independent units.
pub fn dimension_at(tokens: &TokenSet, token: &TokenRef, class: WidthClass) -> Option<f64> {
    match tokens.get(token, class, Theme::Light)? {
        TokenValue::Dimension { value } => Some(*value),
        _ => None,
    }
}

/// A text style at one width class.
pub fn typography_at<'a>(
    tokens: &'a TokenSet,
    token: &TokenRef,
    class: WidthClass,
) -> Option<&'a Typography> {
    tokens.get(token, class, Theme::Light)?.typography()
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokens::Layer;

    const FILE: &str = r##"{
      "color": { "$type": "color", "surface": { "$value": "#ffffff" },
                 "brand": { "primary": { "$value": "#0a84ff" } } },
      "space": { "$type": "dimension", "md": { "$value": "12px" } },
      "type": { "$type": "typography", "body": { "$value": { "fontSize": "17px" } } }
    }"##;

    const DARK: &str = r##"{
      "color": { "$type": "color", "surface": { "$value": "#000000" },
                 "brand": { "primary": { "$value": "#409cff" } } }
    }"##;

    fn tokens() -> TokenSet {
        let mut set = TokenSet::new();
        let mut diagnostics = Vec::new();
        set.absorb(&Layer::base("weft/tokens.json"), FILE, &mut diagnostics);
        set.absorb(
            &Layer {
                file: "weft/tokens.dark.json".into(),
                theme: Theme::Dark,
                width: None,
            },
            DARK,
            &mut diagnostics,
        );
        assert!(diagnostics.is_empty(), "{diagnostics:?}");
        set
    }

    fn token(written: &str) -> TokenRef {
        TokenRef::parse(written).unwrap()
    }

    #[test]
    fn a_nested_name_becomes_one_member() {
        let brand = token("color.brand.primary");
        assert_eq!(TokenNames::member(&brand), "brandPrimary");
        assert_eq!(TokenNames::qualified(&brand), "WeftColor.brandPrimary");
        assert_eq!(
            TokenNames::custom_property(&brand),
            "--weft-color-brand-primary"
        );
    }

    #[test]
    fn groups_are_named_the_way_each_language_names_a_type() {
        assert_eq!(TokenNames::group(TokenKind::Dimension), "WeftSpace");
        assert_eq!(TokenNames::group(TokenKind::Typography), "WeftType");
        assert_eq!(TokenNames::qualified(&token("space.md")), "WeftSpace.md");
    }

    #[test]
    fn a_colour_comes_back_as_a_pair() {
        let set = tokens();
        let (light, dark) = color_pair(&set, &token("color.surface"), WidthClass::Compact).unwrap();
        assert_eq!(light.hex(), "#ffffff");
        assert_eq!(dark.hex(), "#000000");
    }

    #[test]
    fn a_colour_with_one_value_uses_it_in_both() {
        let mut set = TokenSet::new();
        let mut diagnostics = Vec::new();
        set.absorb(&Layer::base("weft/tokens.json"), FILE, &mut diagnostics);
        let (light, dark) = color_pair(&set, &token("color.surface"), WidthClass::Compact).unwrap();
        assert_eq!(light, dark);
    }

    #[test]
    fn lengths_and_styles_read_at_a_class() {
        let set = tokens();
        assert!(
            (dimension_at(&set, &token("space.md"), WidthClass::Expanded).unwrap() - 12.0).abs()
                < f64::EPSILON
        );
        let style = typography_at(&set, &token("type.body"), WidthClass::Compact).unwrap();
        assert!((style.size - 17.0).abs() < f64::EPSILON);
        assert!(style.uses_system_font());
    }

    #[test]
    fn a_token_with_one_value_everywhere_does_not_vary() {
        let set = tokens();
        assert!(!varies_by_width(&set, &token("space.md")));
        assert!(!varies_by_width(&set, &token("color.surface")));
    }

    #[test]
    fn a_token_overridden_at_a_class_varies() {
        let mut set = tokens();
        let mut diagnostics = Vec::new();
        set.absorb(
            &Layer {
                file: "weft/tokens.expanded.json".into(),
                theme: Theme::Light,
                width: Some(WidthClass::Expanded),
            },
            r#"{ "space": { "$type": "dimension", "md": { "$value": "20px" } } }"#,
            &mut diagnostics,
        );
        assert!(diagnostics.is_empty(), "{diagnostics:?}");
        assert!(varies_by_width(&set, &token("space.md")));
    }

    #[test]
    fn a_token_that_is_not_there_comes_back_empty() {
        let set = tokens();
        assert!(color_pair(&set, &token("color.missing"), WidthClass::Compact).is_none());
        assert!(dimension_at(&set, &token("color.surface"), WidthClass::Compact).is_none());
    }
}
