//! Targets and authoring languages, as open identifiers rather than a closed list.
//!
//! Weft ships three targets and one reader, and nothing in the compiler assumes that is all there
//! will ever be. A target is a short identifier; what it means is carried by the emitter
//! registered for it, so a new platform, or a second framework on an existing one, is a crate
//! that registers itself rather than an edit to the core.

use std::borrow::Borrow;
use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Serialize};

/// A platform, and where it matters the framework, that Weft generates source for.
///
/// Weft's own targets are [`Target::IOS`], [`Target::ANDROID`] and [`Target::WEB`]. An
/// identifier is lowercase letters, digits and hyphens, so `web-react`, `harmonyos` and
/// `macos` are all valid without a change here.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct Target(String);

impl Target {
    /// `SwiftUI`, for iPhone and iPad.
    pub const IOS: &'static str = "ios";
    /// Jetpack Compose, for phones, foldables, tablets and `ChromeOS`.
    pub const ANDROID: &'static str = "android";
    /// Vue 3 and `TypeScript`, for every browser, and for anything built on Vue.
    pub const WEB: &'static str = "web";

    /// The targets Weft itself emits for, in the order it reports them.
    pub fn builtin() -> Vec<Target> {
        [Self::IOS, Self::ANDROID, Self::WEB]
            .into_iter()
            .map(Target::known)
            .collect()
    }

    /// A target from an identifier Weft itself defines.
    ///
    /// # Panics
    /// Panics on an identifier Weft's own constants could never produce, which would be a bug
    /// here rather than in a project.
    pub fn known(id: &'static str) -> Self {
        id.parse()
            .expect("Weft's own target identifiers are well formed")
    }

    /// The identifier, as it is written in configuration and on the command line.
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Whether this is one of the targets Weft itself emits for.
    pub fn is_builtin(&self) -> bool {
        matches!(self.0.as_str(), Self::IOS | Self::ANDROID | Self::WEB)
    }

    /// The family an identifier belongs to: everything before the first hyphen.
    ///
    /// `web` and `web-react` share the family `web`, which is what lets a project keep one set
    /// of web adapters across two frameworks.
    pub fn family(&self) -> &str {
        self.0.split('-').next().unwrap_or(&self.0)
    }
}

impl fmt::Display for Target {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl Borrow<str> for Target {
    fn borrow(&self) -> &str {
        &self.0
    }
}

impl AsRef<str> for Target {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

/// An identifier that is not a target name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BadIdentifier(pub String);

impl fmt::Display for BadIdentifier {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "`{}` is not an identifier: use lowercase letters, digits and hyphens, such as \
             `ios`, `web-react` or `harmonyos`",
            self.0
        )
    }
}

impl std::error::Error for BadIdentifier {}

/// Whether `text` is a valid identifier for a target or a language.
fn is_identifier(text: &str) -> bool {
    !text.is_empty()
        && text.len() <= 40
        && text.starts_with(|c: char| c.is_ascii_lowercase())
        && text
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
        && !text.ends_with('-')
        && !text.contains("--")
}

impl FromStr for Target {
    type Err = BadIdentifier;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let id = s.trim().to_ascii_lowercase();
        if is_identifier(&id) {
            Ok(Self(id))
        } else {
            Err(BadIdentifier(s.to_owned()))
        }
    }
}

impl TryFrom<String> for Target {
    type Error = BadIdentifier;

    fn try_from(s: String) -> Result<Self, Self::Error> {
        s.parse()
    }
}

impl From<Target> for String {
    fn from(target: Target) -> Self {
        target.0
    }
}

/// The language a component's one source file is written in.
///
/// Weft ships the Vue reader, and names the two that come next. Like a target, a language is an
/// open identifier: a reader for React, Svelte or anything else registers one of its own.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct Language(String);

impl Language {
    /// A Vue single-file component.
    pub const VUE: &'static str = "vue";
    /// A `SwiftUI` view.
    pub const SWIFT: &'static str = "swift";
    /// A Compose function.
    pub const COMPOSE: &'static str = "compose";

    /// The languages Weft itself names, in the order it reports them.
    pub fn builtin() -> Vec<Language> {
        [Self::VUE, Self::SWIFT, Self::COMPOSE]
            .into_iter()
            .map(Language::known)
            .collect()
    }

    /// A language from an identifier Weft itself defines.
    ///
    /// # Panics
    /// Panics on an identifier Weft's own constants could never produce.
    pub fn known(id: &'static str) -> Self {
        id.parse()
            .expect("Weft's own language identifiers are well formed")
    }

    /// The identifier, as it is written on the command line.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for Language {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl Borrow<str> for Language {
    fn borrow(&self) -> &str {
        &self.0
    }
}

impl FromStr for Language {
    type Err = BadIdentifier;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let id = s.trim().to_ascii_lowercase();
        if is_identifier(&id) {
            Ok(Self(id))
        } else {
            Err(BadIdentifier(s.to_owned()))
        }
    }
}

impl TryFrom<String> for Language {
    type Error = BadIdentifier;

    fn try_from(s: String) -> Result<Self, Self::Error> {
        s.parse()
    }
}

impl From<Language> for String {
    fn from(language: Language) -> Self {
        language.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_three_weft_ships_are_known() {
        let targets = Target::builtin();
        assert_eq!(targets.len(), 3);
        assert!(targets.iter().all(Target::is_builtin));
        assert_eq!(targets[0].as_str(), "ios");
    }

    #[test]
    fn a_target_weft_never_heard_of_is_still_valid() {
        for id in [
            "harmonyos",
            "macos",
            "linux",
            "web-react",
            "web-svelte",
            "windows",
            "tv-os2",
        ] {
            let target: Target = id.parse().unwrap_or_else(|e| panic!("{id}: {e}"));
            assert_eq!(target.as_str(), id);
            assert!(!target.is_builtin() || target.as_str() == "web");
        }
    }

    #[test]
    fn an_identifier_is_lowercase_and_hyphenated() {
        assert!("ios".parse::<Target>().is_ok());
        assert_eq!("  IOS ".parse::<Target>().unwrap().as_str(), "ios");
        assert!("".parse::<Target>().is_err());
        assert!("9lives".parse::<Target>().is_err());
        assert!("web_react".parse::<Target>().is_err());
        assert!("web-".parse::<Target>().is_err());
        assert!("web--react".parse::<Target>().is_err());
        assert!("Web React".parse::<Target>().is_err());
    }

    #[test]
    fn a_framework_shares_its_platforms_family() {
        assert_eq!("web-react".parse::<Target>().unwrap().family(), "web");
        assert_eq!("web".parse::<Target>().unwrap().family(), "web");
        assert_eq!("harmonyos".parse::<Target>().unwrap().family(), "harmonyos");
    }

    #[test]
    fn languages_read_the_same_way() {
        assert_eq!(Language::builtin().len(), 3);
        assert_eq!("VUE".parse::<Language>().unwrap().as_str(), "vue");
        assert!("react".parse::<Language>().is_ok());
        assert!("C#".parse::<Language>().is_err());
    }

    #[test]
    fn round_trips_through_json() {
        let target: Target = "harmonyos".parse().unwrap();
        let text = serde_json::to_string(&target).unwrap();
        assert_eq!(text, "\"harmonyos\"");
        assert_eq!(serde_json::from_str::<Target>(&text).unwrap(), target);
    }

    #[test]
    fn a_map_is_keyed_by_the_identifier() {
        use std::collections::BTreeMap;
        let mut map: BTreeMap<Target, u32> = BTreeMap::new();
        map.insert("ios".parse().unwrap(), 1);
        assert_eq!(map.get("ios"), Some(&1));
    }
}
