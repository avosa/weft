//! `weft.config`: the one file that says which toolchains to generate for, whose design the
//! other two targets follow, and where sources and outputs live.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use ir::{Target, Theme, WidthClass};

use crate::version::{Pin, Version};

/// The name of the configuration file, at the root of a project.
pub const CONFIG_FILE: &str = "weft.config";

/// The name of the lock file beside it.
pub const LOCK_FILE: &str = "weft.lock";

/// Everything `weft.config` holds.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Config {
    /// What the project is called and where its sources are.
    pub project: Project,
    /// The toolchain versions and minimum operating systems to generate for.
    pub targets: Targets,
    /// Which platform's design the other two follow, and where the tokens live.
    pub design: Design,
    /// Where each emitter writes.
    pub output: Output,
    /// Where each target finds the app's own components, for a target that imports by file.
    ///
    /// The web imports a component from a path; iOS and Android find one in the module or package
    /// they are already in, so they name nothing here.
    #[serde(default, skip_serializing_if = "Models::is_empty")]
    pub adapters: Models,
    /// Where each target imports the app's translation helper from.
    ///
    /// Every client already has `t(key)`; this says which module to import it from, where the
    /// platform needs an import at all. A target with no entry is one where `t` is already in
    /// scope, as it is in an app's own Swift module.
    #[serde(default, skip_serializing_if = "Models::is_empty")]
    pub translations: Models,
    /// Where the app's model types come from, per target.
    ///
    /// A project with no model types needs none of this, so an empty table is left out of the
    /// file rather than written as a heading with nothing under it.
    #[serde(default, skip_serializing_if = "Models::is_empty")]
    pub models: Models,
}

/// Project-level paths.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Project {
    /// A name for the project, used in generated file headers.
    pub name: String,
    /// Directories holding Weft component sources, in any authoring language.
    pub components: Vec<PathBuf>,
    /// The directory holding adapter declarations.
    pub adapters: PathBuf,
    /// Targets to generate for. Leaving one out skips its emitter entirely, and a target this
    /// build has no emitter for is reported by name.
    pub targets: Vec<Target>,
    /// The one language this project authors in, where it authors in one. A directory holding the
    /// same component in several languages is ambiguous — two files declaring one name is a
    /// question Weft cannot answer — and naming the language answers it.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub language: String,
}

impl Default for Project {
    fn default() -> Self {
        Self {
            name: "app".to_owned(),
            components: vec![PathBuf::from("weft/components")],
            adapters: PathBuf::from("weft/adapters"),
            targets: Target::builtin(),
            language: String::new(),
        }
    }
}

/// The toolchain profile every emitter generates against.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Targets {
    /// The oldest iOS release the generated `SwiftUI` has to run on.
    pub ios_min: Version,
    /// The Swift language version, or `auto` to read it from the Xcode project.
    pub swift: Pin,
    /// The oldest Android SDK level the generated Compose has to run on.
    pub android_min_sdk: Version,
    /// The Kotlin version, or `auto` to read it from the Gradle version catalog.
    pub kotlin: Pin,
    /// The Compose bill of materials, or `auto`.
    pub compose_bom: Pin,
    /// The Vue version the web emitter generates for.
    pub vue: Pin,
    /// Whether to emit Vue's compile-time Vapor components.
    pub vue_vapor: bool,
    /// The TypeScript version that type-checks the generated Vue, or `auto`.
    pub typescript: Pin,
    /// The Vite version hosting the web plugin, or `auto`.
    pub vite: Pin,
}

impl Default for Targets {
    fn default() -> Self {
        Self {
            ios_min: Version::from_parts([17]),
            swift: Pin::Auto,
            android_min_sdk: Version::from_parts([26]),
            kotlin: Pin::Auto,
            compose_bom: Pin::Auto,
            vue: Pin::Fixed(Version::from_parts([3, 5])),
            vue_vapor: false,
            typescript: Pin::Auto,
            vite: Pin::Auto,
        }
    }
}

/// Which platform's design is shared, and where the tokens come from.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Design {
    /// The platform designers sign off on. Its tokens carry to the other two.
    pub reference: Target,
    /// The base DTCG token file, in the 2025.10 format: light, at every width.
    pub tokens: PathBuf,
    /// Further token files, each overriding the base for one appearance or width class.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub layers: Vec<TokenLayer>,
}

impl Default for Design {
    fn default() -> Self {
        Self {
            reference: Target::known(Target::IOS),
            tokens: PathBuf::from("weft/tokens.json"),
            layers: Vec::new(),
        }
    }
}

/// One token file beyond the base, and what it describes.
///
/// Declaring a dark file and a per-width file here keeps the base file the one place a token is
/// named, so a palette never drifts between appearances.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TokenLayer {
    /// The file, relative to the project root.
    pub file: PathBuf,
    /// The appearance it describes.
    #[serde(default)]
    pub theme: Theme,
    /// The width class it describes, or every width when it is left out.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub width: Option<WidthClass>,
}

impl Design {
    /// Every token layer in the order they are read, the base first.
    pub fn token_layers(&self, root: &Path) -> Vec<(PathBuf, Theme, Option<WidthClass>)> {
        let mut layers = Vec::with_capacity(self.layers.len() + 1);
        layers.push((root.join(&self.tokens), Theme::Light, None));
        for layer in &self.layers {
            layers.push((root.join(&layer.file), layer.theme, layer.width));
        }
        layers
    }
}

/// Where each emitter writes its generated source, keyed by target.
///
/// A target with no entry here writes under `generated/<target>`, so a new target needs no
/// configuration to try and one line to place properly.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Output {
    directories: BTreeMap<Target, PathBuf>,
}

/// Where a target imports the app's model types from.
///
/// A model type is the app's, and every platform names its own module for it: a Swift module, a
/// Kotlin package, a JavaScript package. One component cannot carry three names, so the project
/// says them once here and every emitter writes the import its target needs.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Models {
    modules: BTreeMap<Target, String>,
}

impl Models {
    /// The module this target imports models from, when the project names one.
    pub fn module(&self, target: &Target) -> Option<&str> {
        self.modules.get(target).map(String::as_str)
    }

    /// Whether the project names a module for any target at all.
    pub fn is_empty(&self) -> bool {
        self.modules.is_empty()
    }

    /// Name a target's module.
    pub fn set(&mut self, target: Target, module: impl Into<String>) {
        self.modules.insert(target, module.into());
    }
}

impl Output {
    /// Where this target writes, falling back to `generated/<target>`.
    pub fn directory(&self, target: &Target) -> PathBuf {
        self.directories
            .get(target)
            .cloned()
            .unwrap_or_else(|| PathBuf::from("generated").join(target.as_str()))
    }

    /// Whether the project placed this target itself.
    pub fn is_placed(&self, target: &Target) -> bool {
        self.directories.contains_key(target)
    }

    /// Place a target.
    pub fn place(&mut self, target: Target, directory: impl Into<PathBuf>) {
        self.directories.insert(target, directory.into());
    }

    /// Every target the project placed, in identifier order.
    pub fn placed(&self) -> impl Iterator<Item = (&Target, &PathBuf)> {
        self.directories.iter()
    }
}

impl Default for Output {
    fn default() -> Self {
        // The three Weft ships land where each platform's own build expects them.
        let mut directories = BTreeMap::new();
        directories.insert(
            Target::known(Target::IOS),
            PathBuf::from("ios/Generated/Weft"),
        );
        directories.insert(
            Target::known(Target::ANDROID),
            PathBuf::from("android/ui/src/main/kotlin/weft/generated"),
        );
        directories.insert(
            Target::known(Target::WEB),
            PathBuf::from("web/src/weft/generated"),
        );
        Self { directories }
    }
}

impl Config {
    /// Where this target's generated files go, relative to the project root.
    pub fn output_dir(&self, target: &Target) -> PathBuf {
        self.output.directory(target)
    }

    /// Whether this target is generated for at all.
    pub fn generates(&self, target: &Target) -> bool {
        self.project.targets.contains(target)
    }

    /// The targets to generate for, in the order the project wrote them.
    pub fn targets(&self) -> &[Target] {
        &self.project.targets
    }

    /// The configuration as TOML, in the order a reader expects it.
    pub fn to_toml(&self) -> String {
        toml::to_string_pretty(self).unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_cover_the_three_targets_weft_ships() {
        let c = Config::default();
        assert_eq!(c.targets().len(), 3);
        assert_eq!(c.design.reference.as_str(), "ios");
        assert!(c.output_dir(&target("android")).ends_with("generated"));
    }

    #[test]
    fn a_target_weft_never_heard_of_writes_somewhere_sensible() {
        let text = "[project]\ntargets = [\"ios\", \"harmonyos\"]\n";
        let c: Config = toml::from_str(text).unwrap();
        assert!(c.generates(&target("harmonyos")));
        assert_eq!(
            c.output_dir(&target("harmonyos")),
            PathBuf::from("generated/harmonyos")
        );
        assert!(!c.output.is_placed(&target("harmonyos")));
    }

    #[test]
    fn a_project_places_a_new_target_in_one_line() {
        let text = concat!(
            "[project]\n",
            "targets = [\"ios\", \"harmonyos\"]\n",
            "[output]\n",
            "harmonyos = \"harmony/entry/src/main/ets/weft\"\n",
        );
        let c: Config = toml::from_str(text).unwrap();
        assert_eq!(
            c.output_dir(&target("harmonyos")),
            PathBuf::from("harmony/entry/src/main/ets/weft")
        );
        assert!(c.output.is_placed(&target("harmonyos")));
    }

    #[test]
    fn an_identifier_that_is_not_one_is_refused() {
        assert!(toml::from_str::<Config>("[project]\ntargets = [\"Web React\"]\n").is_err());
    }

    fn target(id: &str) -> Target {
        id.parse().unwrap()
    }

    #[test]
    fn round_trips_through_toml() {
        let c = Config::default();
        let text = c.to_toml();
        let back: Config = toml::from_str(&text).unwrap();
        assert_eq!(c, back);
    }

    #[test]
    fn token_layers_read_the_base_first() {
        let text = concat!(
            "[design]\n",
            "tokens = \"weft/tokens.json\"\n",
            "[[design.layers]]\n",
            "file = \"weft/tokens.dark.json\"\n",
            "theme = \"dark\"\n",
            "[[design.layers]]\n",
            "file = \"weft/tokens.expanded.json\"\n",
            "width = \"expanded\"\n",
        );
        let c: Config = toml::from_str(text).unwrap();
        let layers = c.design.token_layers(Path::new("/project"));
        assert_eq!(layers.len(), 3);
        assert_eq!(
            layers[0],
            (
                PathBuf::from("/project/weft/tokens.json"),
                Theme::Light,
                None
            )
        );
        assert_eq!(layers[1].1, Theme::Dark);
        assert_eq!(layers[2].2, Some(WidthClass::Expanded));
    }

    #[test]
    fn skips_an_emitter_a_team_leaves_out() {
        let text = "[project]\ntargets = [\"ios\", \"web\"]\n";
        let c: Config = toml::from_str(text).unwrap();
        assert!(c.generates(&target("ios")));
        assert!(!c.generates(&target("android")));
    }
}
