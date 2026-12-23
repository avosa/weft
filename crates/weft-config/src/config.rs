//! `weft.config`: the one file that says which toolchains to generate for, whose design the
//! other two platforms follow, and where sources and outputs live.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::platform::Platform;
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
    /// Platforms to generate for. Leaving one out skips its emitter entirely.
    pub platforms: Vec<Platform>,
}

impl Default for Project {
    fn default() -> Self {
        Self {
            name: "app".to_owned(),
            components: vec![PathBuf::from("weft/components")],
            adapters: PathBuf::from("weft/adapters"),
            platforms: Platform::ALL.to_vec(),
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
    pub reference: Platform,
    /// The DTCG token file, in the 2025.10 format.
    pub tokens: PathBuf,
}

impl Default for Design {
    fn default() -> Self {
        Self {
            reference: Platform::Ios,
            tokens: PathBuf::from("weft/tokens.json"),
        }
    }
}

/// Where each emitter writes its generated source.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Output {
    /// The Swift package directory the `SwiftUI` emitter writes into.
    pub ios: PathBuf,
    /// The Gradle module directory the Compose emitter writes into.
    pub android: PathBuf,
    /// The directory the Vue emitter writes into.
    pub web: PathBuf,
}

impl Default for Output {
    fn default() -> Self {
        Self {
            ios: PathBuf::from("ios/Generated/Weft"),
            android: PathBuf::from("android/ui/src/main/kotlin/weft/generated"),
            web: PathBuf::from("web/src/weft/generated"),
        }
    }
}

impl Config {
    /// Where this platform's generated files go.
    pub fn output_dir(&self, platform: Platform) -> &Path {
        match platform {
            Platform::Ios => &self.output.ios,
            Platform::Android => &self.output.android,
            Platform::Web => &self.output.web,
        }
    }

    /// Whether this platform is generated for at all.
    pub fn generates(&self, platform: Platform) -> bool {
        self.project.platforms.contains(&platform)
    }

    /// The platforms to generate for, in reporting order.
    pub fn platforms(&self) -> impl Iterator<Item = Platform> + '_ {
        Platform::ALL.into_iter().filter(|p| self.generates(*p))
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
    fn defaults_cover_all_three_platforms() {
        let c = Config::default();
        assert_eq!(c.platforms().count(), 3);
        assert_eq!(c.design.reference, Platform::Ios);
        assert!(c.output_dir(Platform::Android).ends_with("generated"));
    }

    #[test]
    fn round_trips_through_toml() {
        let c = Config::default();
        let text = c.to_toml();
        let back: Config = toml::from_str(&text).unwrap();
        assert_eq!(c, back);
    }

    #[test]
    fn skips_an_emitter_a_team_leaves_out() {
        let text = "[project]\nplatforms = [\"ios\", \"web\"]\n";
        let c: Config = toml::from_str(text).unwrap();
        assert!(c.generates(Platform::Ios));
        assert!(!c.generates(Platform::Android));
    }
}
