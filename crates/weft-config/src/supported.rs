//! The compatibility policy: which toolchain versions this Weft release generates for.
//!
//! Each release supports the current stable and the previous major, and the newest beta is
//! tested in CI. Widening the range is a one-line change here.

use crate::version::{Supported, Version};

/// A toolchain Weft generates against.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Tool {
    /// The Swift language version.
    Swift,
    /// The oldest iOS release the output runs on.
    IosMin,
    /// The Kotlin language version.
    Kotlin,
    /// The Compose bill of materials.
    ComposeBom,
    /// The oldest Android SDK level the output runs on.
    AndroidMinSdk,
    /// The Vue version.
    Vue,
    /// The TypeScript version type-checking the generated Vue.
    TypeScript,
    /// The Vite version hosting the web plugin.
    Vite,
}

impl Tool {
    /// Every toolchain, in the order `weft doctor` reports them.
    pub const ALL: [Tool; 8] = [
        Tool::Swift,
        Tool::IosMin,
        Tool::Kotlin,
        Tool::ComposeBom,
        Tool::AndroidMinSdk,
        Tool::Vue,
        Tool::TypeScript,
        Tool::Vite,
    ];

    /// The key this toolchain has in `[targets]`.
    pub const fn key(self) -> &'static str {
        match self {
            Self::Swift => "swift",
            Self::IosMin => "ios_min",
            Self::Kotlin => "kotlin",
            Self::ComposeBom => "compose_bom",
            Self::AndroidMinSdk => "android_min_sdk",
            Self::Vue => "vue",
            Self::TypeScript => "typescript",
            Self::Vite => "vite",
        }
    }

    /// The range this Weft release accepts.
    pub fn supported(self) -> Supported {
        match self {
            // Swift 6.4 ships with Xcode 27; 6.3 is the previous major teams are still on.
            Self::Swift => Supported::new("6.3", "6.4"),
            Self::IosMin => Supported::new("16", "27"),
            // Kotlin 2.5.0 released 2 December 2026.
            Self::Kotlin => Supported::new("2.4", "2.5"),
            Self::ComposeBom => Supported::new("2025.01.00", "2026.12.00"),
            // SDK 24 is the oldest Compose supports; 37 is the newest level Weft knows.
            Self::AndroidMinSdk => Supported::new("24", "37"),
            // 3.6 with Vapor Mode is a release candidate, tested but not the default.
            Self::Vue => Supported::new("3.4", "3.6"),
            Self::TypeScript => Supported::new("5.8", "7.0"),
            Self::Vite => Supported::new("7", "8"),
        }
    }

    /// Whether `version` is one this Weft release generates for.
    pub fn accepts(self, version: &Version) -> bool {
        self.supported().accepts(version)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn todays_stable_toolchains_are_accepted() {
        assert!(Tool::Swift.accepts(&"6.3.3".parse().unwrap()));
        assert!(Tool::Kotlin.accepts(&"2.5.0".parse().unwrap()));
        assert!(Tool::Vue.accepts(&"3.5".parse().unwrap()));
        assert!(Tool::Vue.accepts(&"3.6.0-rc.1".parse().unwrap()));
        assert!(Tool::TypeScript.accepts(&"7.0".parse().unwrap()));
        assert!(Tool::Vite.accepts(&"8.1".parse().unwrap()));
        assert!(Tool::IosMin.accepts(&"17".parse().unwrap()));
        assert!(Tool::AndroidMinSdk.accepts(&"26".parse().unwrap()));
    }

    #[test]
    fn a_version_from_the_future_is_rejected_by_name() {
        assert!(!Tool::Swift.accepts(&"7.0".parse().unwrap()));
        assert!(!Tool::Kotlin.accepts(&"3.0".parse().unwrap()));
    }

    #[test]
    fn every_tool_has_a_key_and_a_range() {
        for tool in Tool::ALL {
            assert!(!tool.key().is_empty(), "a toolchain with no key");
            let range = tool.supported();
            assert!(
                range.oldest <= range.newest,
                "{} range is inverted",
                tool.key()
            );
        }
    }
}
