//! Adapters: what a primitive or a component name becomes on each platform.
//!
//! An adapter is marked **brand**, which looks identical everywhere and is driven by tokens, or
//! **platform**, which maps to the native control. An `extern` component is declared in Weft and
//! written by hand on each platform.

use std::collections::BTreeMap;
use std::path::Path;

use diag::{Code, Diagnostic, Span};
use ir::Target;
use serde::{Deserialize, Serialize};

/// How an adapter is meant to look.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    /// Identical on every platform, driven by tokens.
    Brand,
    /// The native control, which differs on purpose.
    Platform,
    /// Declared in Weft, written by hand on each platform.
    Extern,
}

impl Kind {
    /// The word a diagnostic and the documentation use.
    pub const fn word(self) -> &'static str {
        match self {
            Self::Brand => "brand",
            Self::Platform => "platform",
            Self::Extern => "extern",
        }
    }
}

/// What one adapter argument carries, which decides how each target writes it.
///
/// A length is the one that divides the three: a number of points on one, of density-independent
/// pixels on the next, of CSS pixels on the third. Declaring it once in the adapter is what keeps
/// a glyph the same size on all three rather than each platform's own default.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Wants {
    /// Anything the platform's own compiler can check: a word, a colour, a name.
    #[default]
    Value,
    /// A length on the screen, written in each platform's own unit.
    Length,
    /// A whole number of things, never a measurement.
    Count,
}

/// One adapter, as the file declares it.
///
/// Every key that is not `kind` or `doc` names a target, so adapting a component for a target
/// Weft has never heard of is one line in a file rather than a change to Weft.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Adapter {
    /// Whether it is brand, platform or extern.
    pub kind: Kind,
    /// What the component is for, carried into the generated code.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub doc: Option<String>,
    /// What it takes, where the declaration says.
    ///
    /// An adapter is written by hand on each platform, so Weft cannot read its signature — but a
    /// declaration can say what it takes, and then a component handing it anything else is a
    /// diagnostic rather than generated code that does not compile. An adapter that declares
    /// nothing is taken at its word and checked by the platform's own compiler, which is where
    /// every adapter started.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub takes: Vec<String>,
    /// The symbol to write on each target.
    #[serde(flatten)]
    symbols: BTreeMap<Target, String>,
}

impl Adapter {
    /// An adapter of `kind` with no target named yet.
    pub fn new(kind: Kind) -> Self {
        Self {
            kind,
            takes: Vec::new(),
            doc: None,
            symbols: BTreeMap::new(),
        }
    }

    /// The names this adapter takes, without what each one carries.
    pub fn argument_names(&self) -> Vec<String> {
        self.takes
            .iter()
            .map(|takes| Self::split(takes).0.to_owned())
            .collect()
    }

    /// What one argument carries, where the declaration says and `Value` where it does not.
    pub fn wants(&self, name: &str) -> Wants {
        self.takes
            .iter()
            .map(|takes| Self::split(takes))
            .find(|(declared, ..)| *declared == name)
            .map_or(Wants::Value, |(_, wants, _)| wants)
    }

    /// Every argument the declaration gives a default, as the number to write where a component
    /// says nothing.
    ///
    /// A default written here is written into the call on all three, so the glyph is the same
    /// size everywhere rather than whatever each platform's own adapter happened to start at.
    pub fn defaults(&self) -> impl Iterator<Item = (&str, f64)> {
        self.takes
            .iter()
            .map(|takes| Self::split(takes))
            .filter_map(|(name, _, default)| default.map(|value| (name, value)))
    }

    /// One `takes` entry read as its name, what it carries and what it falls back to.
    /// `size: length = 10` says all three; a bare `size` says only the name, which is every
    /// adapter written before this.
    fn split(takes: &str) -> (&str, Wants, Option<f64>) {
        let (head, default) = match takes.split_once('=') {
            Some((head, default)) => (head, default.trim().parse::<f64>().ok()),
            None => (takes, None),
        };
        match head.split_once(':') {
            Some((name, wants)) => (
                name.trim(),
                match wants.trim() {
                    "length" => Wants::Length,
                    "count" => Wants::Count,
                    _ => Wants::Value,
                },
                default,
            ),
            None => (head.trim(), Wants::Value, default),
        }
    }

    /// The symbol this adapter writes on one target.
    ///
    /// A target with nothing of its own falls back to its family, so `web-react` uses the `web`
    /// symbol until a project names one for it.
    pub fn symbol(&self, target: &Target) -> Option<&str> {
        self.symbols
            .get(target)
            .or_else(|| self.symbols.get(target.family()))
            .map(String::as_str)
    }

    /// Name what this component becomes on a target.
    pub fn name_on(&mut self, target: Target, symbol: impl Into<String>) {
        self.symbols.insert(target, symbol.into());
    }

    /// Every target this adapter names, in identifier order.
    pub fn targets(&self) -> impl Iterator<Item = &Target> {
        self.symbols.keys()
    }

    /// Whether the host writes this component by hand.
    pub fn is_extern(&self) -> bool {
        self.kind == Kind::Extern
    }
}

/// Every adapter a project declares.
#[derive(Clone, Debug, Default)]
pub struct Adapters {
    by_name: BTreeMap<String, Adapter>,
}

impl Adapters {
    /// An empty set.
    pub fn new() -> Self {
        Self::default()
    }

    /// The adapter for a name.
    pub fn get(&self, name: &str) -> Option<&Adapter> {
        self.by_name.get(name)
    }

    /// Whether a name is declared.
    pub fn contains(&self, name: &str) -> bool {
        self.by_name.contains_key(name)
    }

    /// How many are declared.
    pub fn len(&self) -> usize {
        self.by_name.len()
    }

    /// Whether none are declared.
    pub fn is_empty(&self) -> bool {
        self.by_name.is_empty()
    }

    /// Every declared name, in order.
    pub fn names(&self) -> impl Iterator<Item = &str> {
        self.by_name.keys().map(String::as_str)
    }

    /// Declare one.
    pub fn insert(&mut self, name: impl Into<String>, adapter: Adapter) {
        self.by_name.insert(name.into(), adapter);
    }

    /// Read one adapter file, checking that each adapter covers every target it must.
    pub fn absorb(&mut self, path: &Path, text: &str, targets: &[Target]) -> Vec<Diagnostic> {
        let mut diagnostics = Vec::new();
        let declared: BTreeMap<String, Adapter> = match toml::from_str(text) {
            Ok(declared) => declared,
            Err(error) => {
                let message = error.message().to_owned();
                return vec![
                    Diagnostic::error(Code::AdapterInvalid)
                        .message(message.lines().next().unwrap_or(&message).to_owned())
                        .at(path, span_of(&error), "here")
                        .help(
                            "an adapter is a table naming `kind` and a symbol for each platform \
                             you generate for",
                        ),
                ];
            }
        };

        for (name, adapter) in declared {
            if adapter.kind != Kind::Extern {
                let missing: Vec<&str> = targets
                    .iter()
                    .filter(|target| adapter.symbol(target).is_none())
                    .map(Target::as_str)
                    .collect();
                if !missing.is_empty() {
                    diagnostics.push(
                        Diagnostic::error(Code::AdapterInvalid)
                            .message(format!(
                                "`{name}` names no component for {}",
                                missing.join(" or ")
                            ))
                            .at(path, Span::ZERO, "declared here")
                            .help(format!(
                                "add `{} = \"...\"`, or mark it `kind = \"extern\"` and write it \
                                 by hand",
                                missing[0]
                            )),
                    );
                    continue;
                }
            }
            self.insert(name, adapter);
        }
        diagnostics
    }

    /// Read every `*.toml` in an adapter directory.
    pub fn load(directory: &Path, targets: &[Target]) -> (Self, Vec<Diagnostic>) {
        let mut adapters = Self::new();
        let mut diagnostics = Vec::new();
        let Ok(entries) = std::fs::read_dir(directory) else {
            // A project with no adapters composes primitives only, which is fine.
            return (adapters, diagnostics);
        };
        let mut files: Vec<std::path::PathBuf> = entries
            .filter_map(Result::ok)
            .map(|entry| entry.path())
            .filter(|path| path.extension().is_some_and(|e| e == "toml"))
            .collect();
        files.sort();
        for file in files {
            match std::fs::read_to_string(&file) {
                Ok(text) => diagnostics.extend(adapters.absorb(&file, &text, targets)),
                Err(error) => diagnostics.push(
                    Diagnostic::error(Code::AdapterInvalid)
                        .message(format!("this adapter file could not be read: {error}"))
                        .at(&file, Span::ZERO, "here"),
                ),
            }
        }
        (adapters, diagnostics)
    }
}

fn span_of(error: &toml::de::Error) -> Span {
    error.span().map_or(Span::ZERO, |range| {
        Span::new(
            u32::try_from(range.start).unwrap_or(0),
            u32::try_from(range.end).unwrap_or(0),
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const FILE: &str = r#"
[Avatar]
kind = "brand"
ios = "AppAvatar"
android = "AppAvatar"
web = "AppAvatar"
doc = "A person's picture, a rounded square on every platform"

[Toggle]
kind = "platform"
ios = "Toggle"
android = "Switch"
web = "GSwitch"

[MapView]
kind = "extern"
"#;

    fn targets(ids: &[&str]) -> Vec<Target> {
        ids.iter().map(|id| id.parse().unwrap()).collect()
    }

    fn target(id: &str) -> Target {
        id.parse().unwrap()
    }

    #[test]
    fn reads_every_kind() {
        let mut adapters = Adapters::new();
        let diagnostics = adapters.absorb(
            Path::new("weft/adapters/app.toml"),
            FILE,
            &targets(&["ios", "android", "web"]),
        );
        assert!(diagnostics.is_empty(), "{diagnostics:?}");
        assert_eq!(adapters.len(), 3);
        assert_eq!(adapters.get("Avatar").unwrap().kind, Kind::Brand);
        assert_eq!(
            adapters.get("Toggle").unwrap().symbol(&target("android")),
            Some("Switch")
        );
        assert!(adapters.get("MapView").unwrap().is_extern());
        assert_eq!(
            adapters.names().collect::<Vec<_>>(),
            vec!["Avatar", "MapView", "Toggle"]
        );
    }

    #[test]
    fn a_target_weft_never_heard_of_is_named_like_any_other() {
        let mut adapters = Adapters::new();
        let diagnostics = adapters.absorb(
            Path::new("weft/adapters/app.toml"),
            "[Avatar]\nkind = \"brand\"\nios = \"AppAvatar\"\nharmonyos = \"AppAvatar\"\n",
            &targets(&["ios", "harmonyos"]),
        );
        assert!(diagnostics.is_empty(), "{diagnostics:?}");
        let avatar = adapters.get("Avatar").unwrap();
        assert_eq!(avatar.symbol(&target("harmonyos")), Some("AppAvatar"));
        assert_eq!(avatar.targets().count(), 2);
    }

    #[test]
    fn a_framework_falls_back_to_its_platforms_symbol() {
        let mut adapters = Adapters::new();
        let diagnostics = adapters.absorb(
            Path::new("weft/adapters/app.toml"),
            "[Avatar]\nkind = \"brand\"\nweb = \"AppAvatar\"\n",
            &targets(&["web", "web-react"]),
        );
        assert!(diagnostics.is_empty(), "{diagnostics:?}");
        assert_eq!(
            adapters.get("Avatar").unwrap().symbol(&target("web-react")),
            Some("AppAvatar")
        );
    }

    #[test]
    fn a_framework_may_name_its_own_symbol_instead() {
        let mut adapters = Adapters::new();
        adapters.absorb(
            Path::new("weft/adapters/app.toml"),
            "[Avatar]\nkind = \"brand\"\nweb = \"AppAvatar\"\nweb-react = \"RAvatar\"\n",
            &targets(&["web", "web-react"]),
        );
        let avatar = adapters.get("Avatar").unwrap();
        assert_eq!(avatar.symbol(&target("web-react")), Some("RAvatar"));
        assert_eq!(avatar.symbol(&target("web")), Some("AppAvatar"));
    }

    #[test]
    fn an_adapter_missing_a_target_is_refused() {
        let mut adapters = Adapters::new();
        let diagnostics = adapters.absorb(
            Path::new("weft/adapters/app.toml"),
            "[Avatar]\nkind = \"brand\"\nios = \"AppAvatar\"\n",
            &targets(&["ios", "android", "web"]),
        );
        assert_eq!(diagnostics.len(), 1);
        assert!(
            diagnostics[0].message.contains("android or web"),
            "{diagnostics:?}"
        );
        assert!(adapters.is_empty());
    }

    #[test]
    fn a_target_a_team_does_not_generate_for_is_not_asked_about() {
        let mut adapters = Adapters::new();
        let diagnostics = adapters.absorb(
            Path::new("weft/adapters/app.toml"),
            "[Avatar]\nkind = \"brand\"\nios = \"AppAvatar\"\n",
            &targets(&["ios"]),
        );
        assert!(diagnostics.is_empty(), "{diagnostics:?}");
        assert!(adapters.contains("Avatar"));
    }

    #[test]
    fn an_extern_needs_no_symbol_at_all() {
        let mut adapters = Adapters::new();
        let diagnostics = adapters.absorb(
            Path::new("weft/adapters/app.toml"),
            "[MapView]\nkind = \"extern\"\n",
            &targets(&["ios", "android", "web"]),
        );
        assert!(diagnostics.is_empty(), "{diagnostics:?}");
        assert!(adapters.get("MapView").unwrap().is_extern());
    }

    #[test]
    fn an_unreadable_file_points_at_the_line() {
        let mut adapters = Adapters::new();
        let diagnostics = adapters.absorb(
            Path::new("weft/adapters/app.toml"),
            "[Avatar]\nkind = \"sparkly\"\n",
            &targets(&["ios"]),
        );
        assert_eq!(diagnostics.len(), 1);
        assert_eq!(diagnostics[0].code, Code::AdapterInvalid);
    }

    #[test]
    fn a_key_that_is_not_an_identifier_is_refused() {
        let mut adapters = Adapters::new();
        let diagnostics = adapters.absorb(
            Path::new("weft/adapters/app.toml"),
            "[Avatar]\nkind = \"brand\"\n\"Web React\" = \"RAvatar\"\n",
            &targets(&["ios"]),
        );
        assert_eq!(diagnostics.len(), 1);
        assert_eq!(diagnostics[0].code, Code::AdapterInvalid);
    }

    #[test]
    fn a_project_with_no_adapter_directory_is_fine() {
        let (adapters, diagnostics) =
            Adapters::load(Path::new("weft/does-not-exist"), &targets(&["ios"]));
        assert!(adapters.is_empty());
        assert!(diagnostics.is_empty());
    }
}
