//! Adapters: what a primitive or a component name becomes on each platform.
//!
//! An adapter is marked **brand**, which looks identical everywhere and is driven by tokens, or
//! **platform**, which maps to the native control. An `extern` component is declared in Weft and
//! written by hand on each platform.

use std::collections::BTreeMap;
use std::path::Path;

use serde::{Deserialize, Serialize};
use weft_config::Platform;
use weft_diag::{Code, Diagnostic, Span};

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

/// One adapter, as the file declares it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Adapter {
    /// Whether it is brand, platform or extern.
    pub kind: Kind,
    /// The symbol to write on iOS.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ios: Option<String>,
    /// The symbol to write on Android.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub android: Option<String>,
    /// The symbol to write on web.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub web: Option<String>,
    /// What the component is for, carried into the generated code.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub doc: Option<String>,
}

impl Adapter {
    /// The symbol this adapter writes on one platform.
    pub fn symbol(&self, platform: Platform) -> Option<&str> {
        match platform {
            Platform::Ios => self.ios.as_deref(),
            Platform::Android => self.android.as_deref(),
            Platform::Web => self.web.as_deref(),
        }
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

    /// Read one adapter file, checking that each adapter covers every platform it must.
    pub fn absorb(&mut self, path: &Path, text: &str, platforms: &[Platform]) -> Vec<Diagnostic> {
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
                let missing: Vec<&str> = platforms
                    .iter()
                    .filter(|platform| adapter.symbol(**platform).is_none())
                    .map(|platform| platform.as_str())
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
    pub fn load(directory: &Path, platforms: &[Platform]) -> (Self, Vec<Diagnostic>) {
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
                Ok(text) => diagnostics.extend(adapters.absorb(&file, &text, platforms)),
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
ios = "GossAvatar"
android = "GossAvatar"
web = "GAvatar"
doc = "A person's picture, round on no platform"

[Toggle]
kind = "platform"
ios = "Toggle"
android = "Switch"
web = "GSwitch"

[MapView]
kind = "extern"
"#;

    #[test]
    fn reads_every_kind() {
        let mut adapters = Adapters::new();
        let diagnostics =
            adapters.absorb(Path::new("weft/adapters/goss.toml"), FILE, &Platform::ALL);
        assert!(diagnostics.is_empty(), "{diagnostics:?}");
        assert_eq!(adapters.len(), 3);
        assert_eq!(adapters.get("Avatar").unwrap().kind, Kind::Brand);
        assert_eq!(
            adapters.get("Toggle").unwrap().symbol(Platform::Android),
            Some("Switch")
        );
        assert!(adapters.get("MapView").unwrap().is_extern());
        assert_eq!(
            adapters.names().collect::<Vec<_>>(),
            vec!["Avatar", "MapView", "Toggle"]
        );
    }

    #[test]
    fn an_adapter_missing_a_platform_is_refused() {
        let mut adapters = Adapters::new();
        let diagnostics = adapters.absorb(
            Path::new("weft/adapters/goss.toml"),
            "[Avatar]\nkind = \"brand\"\nios = \"GossAvatar\"\n",
            &Platform::ALL,
        );
        assert_eq!(diagnostics.len(), 1);
        assert!(
            diagnostics[0].message.contains("android or web"),
            "{diagnostics:?}"
        );
        assert!(adapters.is_empty());
    }

    #[test]
    fn a_platform_a_team_does_not_generate_for_is_not_asked_about() {
        let mut adapters = Adapters::new();
        let diagnostics = adapters.absorb(
            Path::new("weft/adapters/goss.toml"),
            "[Avatar]\nkind = \"brand\"\nios = \"GossAvatar\"\n",
            &[Platform::Ios],
        );
        assert!(diagnostics.is_empty(), "{diagnostics:?}");
        assert!(adapters.contains("Avatar"));
    }

    #[test]
    fn an_extern_needs_no_symbol_at_all() {
        let mut adapters = Adapters::new();
        let diagnostics = adapters.absorb(
            Path::new("weft/adapters/goss.toml"),
            "[MapView]\nkind = \"extern\"\n",
            &Platform::ALL,
        );
        assert!(diagnostics.is_empty(), "{diagnostics:?}");
        assert!(adapters.get("MapView").unwrap().is_extern());
    }

    #[test]
    fn an_unreadable_file_points_at_the_line() {
        let mut adapters = Adapters::new();
        let diagnostics = adapters.absorb(
            Path::new("weft/adapters/goss.toml"),
            "[Avatar]\nkind = \"sparkly\"\n",
            &Platform::ALL,
        );
        assert_eq!(diagnostics.len(), 1);
        assert_eq!(diagnostics[0].code, Code::AdapterInvalid);
    }

    #[test]
    fn a_project_with_no_adapter_directory_is_fine() {
        let (adapters, diagnostics) =
            Adapters::load(Path::new("weft/does-not-exist"), &Platform::ALL);
        assert!(adapters.is_empty());
        assert!(diagnostics.is_empty());
    }
}
