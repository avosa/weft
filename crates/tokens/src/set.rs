//! The resolved token set: one value per token, per width class, per theme.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use diag::{Code, Diagnostic, Span};
use ir::{Responsive, Theme, Themed, TokenKind, TokenRef, WidthClass};

use crate::dtcg;
use crate::value::TokenValue;

/// One token file, and which appearance and width class it describes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Layer {
    /// The file to read.
    pub file: PathBuf,
    /// The appearance it describes.
    pub theme: Theme,
    /// The width class it describes, or the base when it describes every width.
    pub width: Option<WidthClass>,
}

impl Layer {
    /// The base layer: light, every width.
    pub fn base(file: impl Into<PathBuf>) -> Self {
        Self {
            file: file.into(),
            theme: Theme::Light,
            width: None,
        }
    }

    /// The class this layer writes into.
    pub fn class(&self) -> WidthClass {
        self.width.unwrap_or(WidthClass::Compact)
    }

    /// A one-line description for a diagnostic.
    pub fn describe(&self) -> String {
        match self.width {
            Some(width) => format!("{} at {width}", self.theme),
            None => self.theme.to_string(),
        }
    }
}

/// Every token a project declares, resolved.
///
/// Compared by value, because a session that reads the tokens again has to know whether anything
/// in them actually moved: a token is named by any component, so a change in one is a change in
/// everything, and a save that changed nothing must not rebuild the world.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TokenSet {
    values: BTreeMap<TokenRef, Responsive<Themed<TokenValue>>>,
    descriptions: BTreeMap<TokenRef, String>,
}

impl TokenSet {
    /// An empty set.
    pub fn new() -> Self {
        Self::default()
    }

    /// How many tokens are declared.
    pub fn len(&self) -> usize {
        self.values.len()
    }

    /// Whether nothing is declared.
    pub fn is_empty(&self) -> bool {
        self.values.is_empty()
    }

    /// Every token, in name order.
    pub fn iter(&self) -> impl Iterator<Item = (&TokenRef, &Responsive<Themed<TokenValue>>)> {
        self.values.iter()
    }

    /// Whether a token is the same at every width, so reading it needs no measurement.
    ///
    /// A token that varies is a function of the width on the platforms that take it as one, which
    /// is why anything standing a token in — a preview, a stand-in — asks this first.
    #[must_use]
    pub fn is_uniform(&self, token: &TokenRef) -> bool {
        self.values
            .get(token)
            .is_some_and(ir::Responsive::is_uniform)
    }

    /// Every token in one group, in name order.
    pub fn in_group(&self, kind: TokenKind) -> impl Iterator<Item = &TokenRef> {
        self.values.keys().filter(move |r| r.kind == kind)
    }

    /// What a token is for, when the file said.
    pub fn description(&self, token: &TokenRef) -> Option<&str> {
        self.descriptions.get(token).map(String::as_str)
    }

    /// The value of a token at one width class, in one appearance.
    pub fn get(&self, token: &TokenRef, class: WidthClass, theme: Theme) -> Option<&TokenValue> {
        self.values
            .get(token)
            .and_then(|r| r.at(class))
            .map(|t| t.at(theme))
    }

    /// The value given for `theme` itself at one width class, with no falling back: the
    /// higher-contrast forms are read this way, since a colour with none keeps its base.
    pub fn given(&self, token: &TokenRef, class: WidthClass, theme: Theme) -> Option<&TokenValue> {
        self.values
            .get(token)
            .and_then(|r| r.at(class))
            .and_then(|t| t.given(theme))
    }

    /// Whether any token carries a higher-contrast form.
    pub fn has_contrast(&self) -> bool {
        self.values
            .values()
            .any(|r| r.entries().any(|(_, themed)| themed.has_contrast()))
    }

    /// The value of a token at the compact class in the light appearance, which is the base.
    pub fn base(&self, token: &TokenRef) -> Option<&TokenValue> {
        self.get(token, WidthClass::Compact, Theme::Light)
    }

    /// Whether a token is declared at all.
    pub fn contains(&self, token: &TokenRef) -> bool {
        self.values.contains_key(token)
    }

    /// Give a token a value at one class and appearance, inheriting whatever it already had.
    pub fn put(&mut self, token: TokenRef, class: WidthClass, theme: Theme, value: TokenValue) {
        let responsive = self.values.entry(token).or_default();
        let mut themed = responsive
            .at(class)
            .cloned()
            .unwrap_or_else(|| Themed::both(value.clone()));
        themed.set(theme, value);
        responsive.insert(class, themed);
    }

    /// Record what a token is for.
    pub fn describe(&mut self, token: TokenRef, description: impl Into<String>) {
        self.descriptions.insert(token, description.into());
    }

    /// Look a token up, reporting a name no token has with the closest one that does.
    pub fn resolve(
        &self,
        token: &TokenRef,
        file: &Path,
        span: Span,
    ) -> Result<&Responsive<Themed<TokenValue>>, Diagnostic> {
        if let Some(found) = self.values.get(token) {
            return Ok(found);
        }
        let names: Vec<String> = self.in_group(token.kind).map(|r| r.name.clone()).collect();
        let mut diagnostic = Diagnostic::error(Code::UnknownToken)
            .message(format!("no token is called `{}`", token.written()))
            .at(file, span, "here");
        if let Some(closest) = diag::closest(&token.name, names.iter().map(String::as_str)) {
            diagnostic =
                diagnostic.help(format!("did you mean `{}.{closest}`?", token.kind.prefix()));
        } else if names.is_empty() {
            diagnostic = diagnostic.help(format!(
                "no `{}` tokens are declared at all",
                token.kind.prefix()
            ));
        } else {
            // Nothing is close, so name what the group actually holds rather than guessing.
            diagnostic = diagnostic.help(format!(
                "the `{}` tokens are {}",
                token.kind.prefix(),
                Self::list(&names, 8)
            ));
        }
        Err(diagnostic)
    }

    /// The names in a group, as a help line, with the tail summarised past `limit`.
    fn list(names: &[String], limit: usize) -> String {
        let shown: Vec<String> = names
            .iter()
            .take(limit)
            .map(|name| format!("`{name}`"))
            .collect();
        if names.len() > limit {
            format!("{}, and {} more", shown.join(", "), names.len() - limit)
        } else {
            shown.join(", ")
        }
    }

    /// Check that a token fits where it is used, so a colour never lands on a spacing property.
    pub fn check_kind(
        &self,
        token: &TokenRef,
        wanted: TokenKind,
        file: &Path,
        span: Span,
    ) -> Result<(), Diagnostic> {
        let value = self.base(token).ok_or_else(|| {
            Diagnostic::error(Code::UnknownToken)
                .message(format!("no token is called `{}`", token.written()))
                .at(file, span, "here")
        })?;
        if value.fits(wanted) {
            return Ok(());
        }
        Err(Diagnostic::error(Code::TokenTypeMismatch)
            .message(format!(
                "this property takes a {} token, and `{}` is a {}",
                wanted.prefix(),
                token.written(),
                value.kind().prefix()
            ))
            .at(file, span, "here")
            .help(format!("use a token from the `{}` group", wanted.prefix())))
    }

    /// Every colour that is the same in light and dark, which is almost always an oversight.
    pub fn colors_without_dark_form(&self) -> Vec<&TokenRef> {
        self.values
            .iter()
            .filter(|(token, responsive)| {
                token.kind == TokenKind::Color
                    && responsive.entries().all(|(_, themed)| themed.is_uniform())
            })
            .map(|(token, _)| token)
            .collect()
    }

    /// Warn about every colour with no dark form, naming the file the base layer came from.
    pub fn report_missing_dark_forms(&self, file: &Path) -> Vec<Diagnostic> {
        self.dark_form_diagnostics(file, Diagnostic::warning)
    }

    /// Refuse every colour with no dark form: a build draws in both appearances, so a colour that
    /// was never reasoned about in the dark is a defect, not a note.
    pub fn require_dark_forms(&self, file: &Path) -> Vec<Diagnostic> {
        self.dark_form_diagnostics(file, Diagnostic::error)
    }

    fn dark_form_diagnostics(&self, file: &Path, make: fn(Code) -> Diagnostic) -> Vec<Diagnostic> {
        self.colors_without_dark_form()
            .into_iter()
            .map(|token| {
                make(Code::ColorWithoutDarkForm)
                    .message(format!(
                        "`{}` is the same in light and dark",
                        token.written()
                    ))
                    .at(file, Span::ZERO, "declared here")
                    .help(format!(
                        "give `{}` a value in the dark token layer",
                        token.written()
                    ))
            })
            .collect()
    }

    /// Read every layer in order, each one overriding what came before.
    pub fn load(layers: &[Layer]) -> (Self, Vec<Diagnostic>) {
        let mut set = Self::new();
        let mut diagnostics = Vec::new();
        for layer in layers {
            match std::fs::read_to_string(&layer.file) {
                Ok(text) => set.absorb(layer, &text, &mut diagnostics),
                Err(error) => diagnostics.push(
                    Diagnostic::error(Code::TokenFileInvalid)
                        .message(format!(
                            "the {} token layer could not be read: {error}",
                            layer.describe()
                        ))
                        .at(&layer.file, Span::ZERO, "named here"),
                ),
            }
        }
        (set, diagnostics)
    }

    /// Read one layer's text into the set.
    pub fn absorb(&mut self, layer: &Layer, text: &str, diagnostics: &mut Vec<Diagnostic>) {
        let mut file = match dtcg::read(&layer.file, text) {
            Ok(file) => file,
            Err(error) => {
                diagnostics.push(error);
                return;
            }
        };
        diagnostics.extend(dtcg::resolve_aliases(&mut file));

        for (name, token) in &file.tokens {
            let Some(reference) = TokenRef::parse(name) else {
                diagnostics.push(
                    Diagnostic::error(Code::TokenFileInvalid)
                        .message(format!("`{name}` is not inside a group Weft knows"))
                        .at(&layer.file, Span::ZERO, "here")
                        .help(format!(
                            "the groups are {}",
                            TokenKind::ALL
                                .iter()
                                .map(|k| format!("`{}`", k.prefix()))
                                .collect::<Vec<_>>()
                                .join(", ")
                        )),
                );
                continue;
            };
            match dtcg::interpret(&layer.file, name, token, reference.kind) {
                Ok(value) => {
                    if let Some(description) = &token.description {
                        self.describe(reference.clone(), description);
                    }
                    self.put(reference, layer.class(), layer.theme, value);
                }
                Err(error) => diagnostics.push(error),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::value::Color;

    const BASE: &str = r##"{
      "color": { "$type": "color", "surface": { "$value": "#ffffff" },
                 "ink": { "$value": "#111111", "$description": "Body text" } },
      "space": { "$type": "dimension", "md": { "$value": "12px" }, "lg": { "$value": "20px" } },
      "radius": { "$type": "dimension", "lg": { "$value": "16px" } }
    }"##;

    const DARK: &str = r##"{
      "color": { "$type": "color", "surface": { "$value": "#1c1c1e" },
                 "ink": { "$value": "#f2f2f7" } }
    }"##;

    const EXPANDED: &str = r#"{ "space": { "$type": "dimension", "lg": { "$value": "32px" } } }"#;

    fn set() -> TokenSet {
        let mut set = TokenSet::new();
        let mut diagnostics = Vec::new();
        set.absorb(&Layer::base("weft/tokens.json"), BASE, &mut diagnostics);
        set.absorb(
            &Layer {
                file: "weft/tokens.dark.json".into(),
                theme: Theme::Dark,
                width: None,
            },
            DARK,
            &mut diagnostics,
        );
        set.absorb(
            &Layer {
                file: "weft/tokens.expanded.json".into(),
                theme: Theme::Light,
                width: Some(WidthClass::Expanded),
            },
            EXPANDED,
            &mut diagnostics,
        );
        assert!(diagnostics.is_empty(), "{diagnostics:?}");
        set
    }

    fn token(written: &str) -> TokenRef {
        TokenRef::parse(written).unwrap()
    }

    #[test]
    fn a_dark_layer_overrides_only_the_dark_appearance() {
        let set = set();
        let surface = token("color.surface");
        assert_eq!(
            set.get(&surface, WidthClass::Compact, Theme::Light)
                .unwrap()
                .color()
                .unwrap(),
            Color::rgb(255, 255, 255)
        );
        assert_eq!(
            set.get(&surface, WidthClass::Compact, Theme::Dark)
                .unwrap()
                .color()
                .unwrap(),
            Color::rgb(0x1c, 0x1c, 0x1e)
        );
    }

    #[test]
    fn a_width_layer_overrides_from_that_class_upward() {
        let set = set();
        let lg = token("space.lg");
        let at = |class| {
            set.get(&lg, class, Theme::Light)
                .unwrap()
                .dimension()
                .unwrap()
        };
        assert!((at(WidthClass::Compact) - 20.0).abs() < f64::EPSILON);
        assert!((at(WidthClass::Medium) - 20.0).abs() < f64::EPSILON);
        assert!((at(WidthClass::Expanded) - 32.0).abs() < f64::EPSILON);
        assert!((at(WidthClass::XLarge) - 32.0).abs() < f64::EPSILON);
    }

    #[test]
    fn a_width_layer_keeps_the_dark_value_it_inherits() {
        let mut set = set();
        let mut diagnostics = Vec::new();
        set.absorb(
            &Layer {
                file: "weft/tokens.expanded.json".into(),
                theme: Theme::Light,
                width: Some(WidthClass::Expanded),
            },
            r##"{ "color": { "$type": "color", "surface": { "$value": "#fafafa" } } }"##,
            &mut diagnostics,
        );
        let surface = token("color.surface");
        assert_eq!(
            set.get(&surface, WidthClass::Expanded, Theme::Dark)
                .unwrap()
                .color()
                .unwrap(),
            Color::rgb(0x1c, 0x1c, 0x1e)
        );
        assert_eq!(
            set.get(&surface, WidthClass::Expanded, Theme::Light)
                .unwrap()
                .color()
                .unwrap(),
            Color::rgb(0xfa, 0xfa, 0xfa)
        );
    }

    #[test]
    fn a_radius_token_reads_as_its_own_group() {
        let set = set();
        let radius = token("radius.lg");
        assert_eq!(radius.kind, TokenKind::Radius);
        assert!((set.base(&radius).unwrap().dimension().unwrap() - 16.0).abs() < f64::EPSILON);
        assert!(
            set.check_kind(
                &radius,
                TokenKind::Dimension,
                Path::new("a.ui.vue"),
                Span::ZERO
            )
            .is_ok()
        );
    }

    #[test]
    fn an_unknown_token_names_the_one_that_was_meant() {
        let set = set();
        let error = set
            .resolve(&token("color.surfce"), Path::new("a.ui.vue"), Span::ZERO)
            .unwrap_err();
        assert_eq!(error.code, Code::UnknownToken);
        assert!(
            error.help.as_deref().unwrap().contains("color.surface"),
            "{error:?}"
        );
    }

    #[test]
    fn a_name_nothing_is_close_to_lists_the_group() {
        let set = set();
        let error = set
            .resolve(&token("space.enormous"), Path::new("a.ui.vue"), Span::ZERO)
            .unwrap_err();
        let help = error.help.as_deref().unwrap();
        assert!(help.contains("`lg`"), "{help}");
        assert!(help.contains("`md`"), "{help}");
    }

    #[test]
    fn a_long_group_is_summarised_rather_than_printed_whole() {
        let names: Vec<String> = (0..12).map(|i| format!("step{i}")).collect();
        let listed = TokenSet::list(&names, 8);
        assert!(listed.ends_with("and 4 more"), "{listed}");
    }

    #[test]
    fn an_empty_group_says_so_rather_than_guessing() {
        let set = set();
        let error = set
            .resolve(&token("duration.quick"), Path::new("a.ui.vue"), Span::ZERO)
            .unwrap_err();
        assert!(
            error
                .help
                .as_deref()
                .unwrap()
                .contains("no `duration` tokens"),
            "{error:?}"
        );
    }

    #[test]
    fn a_colour_on_a_spacing_property_is_refused() {
        let set = set();
        let error = set
            .check_kind(
                &token("color.surface"),
                TokenKind::Dimension,
                Path::new("a.ui.vue"),
                Span::ZERO,
            )
            .unwrap_err();
        assert_eq!(error.code, Code::TokenTypeMismatch);
        assert!(
            error.message.contains("takes a space token"),
            "{}",
            error.message
        );
    }

    #[test]
    fn every_colour_with_no_dark_form_is_reported() {
        let mut set = TokenSet::new();
        let mut diagnostics = Vec::new();
        set.absorb(&Layer::base("weft/tokens.json"), BASE, &mut diagnostics);
        let missing = set.colors_without_dark_form();
        assert_eq!(missing.len(), 2);
        let warnings = set.report_missing_dark_forms(Path::new("weft/tokens.json"));
        assert!(
            warnings
                .iter()
                .all(|w| w.code == Code::ColorWithoutDarkForm)
        );
        assert!(warnings.iter().all(|w| !w.is_error()));
    }

    #[test]
    fn a_full_dark_layer_leaves_nothing_to_report() {
        assert_eq!(set().colors_without_dark_form(), Vec::<&TokenRef>::new());
    }

    #[test]
    fn keeps_the_description_a_file_gave() {
        assert_eq!(set().description(&token("color.ink")), Some("Body text"));
        assert_eq!(set().description(&token("space.md")), None);
    }

    #[test]
    fn a_token_outside_every_group_is_reported_with_the_groups() {
        let mut set = TokenSet::new();
        let mut diagnostics = Vec::new();
        set.absorb(
            &Layer::base("weft/tokens.json"),
            r##"{ "shadow": { "$type": "color", "card": { "$value": "#000" } } }"##,
            &mut diagnostics,
        );
        assert_eq!(diagnostics.len(), 1);
        assert!(
            diagnostics[0].help.as_deref().unwrap().contains("`color`"),
            "{diagnostics:?}"
        );
        assert!(set.is_empty());
    }

    #[test]
    fn a_missing_file_is_reported_against_the_layer_that_named_it() {
        let (set, diagnostics) = TokenSet::load(&[Layer::base("weft/does-not-exist.json")]);
        assert!(set.is_empty());
        assert_eq!(diagnostics.len(), 1);
        assert!(
            diagnostics[0].message.contains("light token layer"),
            "{diagnostics:?}"
        );
    }

    #[test]
    fn groups_are_listed_in_name_order() {
        let set = set();
        let names: Vec<&str> = set
            .in_group(TokenKind::Dimension)
            .map(|r| r.name.as_str())
            .collect();
        assert_eq!(names, vec!["lg", "md"]);
        assert_eq!(set.len(), 5);
        assert!(set.contains(&token("color.ink")));
        assert!(!set.contains(&token("color.accent")));
    }
}
