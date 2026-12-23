//! The three platforms Weft generates for.

use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Serialize};

/// A platform Weft emits source code for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Platform {
    /// `SwiftUI`, for iPhone and iPad.
    Ios,
    /// Jetpack Compose, for phones, foldables, tablets and `ChromeOS`.
    Android,
    /// Vue 3 and `TypeScript`, for mobile, tablet and desktop browsers.
    Web,
}

impl Platform {
    /// All three, in the order Weft reports them.
    pub const ALL: [Platform; 3] = [Platform::Ios, Platform::Android, Platform::Web];

    /// The lowercase name used in configuration and on the command line.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Ios => "ios",
            Self::Android => "android",
            Self::Web => "web",
        }
    }

    /// The name of the authoring language whose reader produces this platform's output.
    pub const fn language(self) -> &'static str {
        match self {
            Self::Ios => "swift",
            Self::Android => "compose",
            Self::Web => "vue",
        }
    }

    /// The extension of a source file authored for this platform's language.
    pub const fn source_extension(self) -> &'static str {
        match self {
            Self::Ios => "ui.swift",
            Self::Android => "ui.kt",
            Self::Web => "ui.vue",
        }
    }

    /// The extension of a file this platform's emitter writes.
    pub const fn output_extension(self) -> &'static str {
        match self {
            Self::Ios => "swift",
            Self::Android => "kt",
            Self::Web => "vue",
        }
    }

    /// The smallest touch target the platform's guidelines ask for, in its own units.
    pub const fn min_touch_target(self) -> f32 {
        match self {
            // 44 points on iOS; 48 density-independent pixels on Android, and web has no rule
            // of its own, so it takes the larger and keeps one design honest everywhere.
            Self::Ios => 44.0,
            Self::Android | Self::Web => 48.0,
        }
    }
}

impl fmt::Display for Platform {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// A platform name Weft does not know.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnknownPlatform(pub String);

impl fmt::Display for UnknownPlatform {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "`{}` is not ios, android or web", self.0)
    }
}

impl std::error::Error for UnknownPlatform {}

impl FromStr for Platform {
    type Err = UnknownPlatform;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_ascii_lowercase().as_str() {
            "ios" | "swift" | "swiftui" => Ok(Self::Ios),
            "android" | "kotlin" | "compose" => Ok(Self::Android),
            "web" | "vue" => Ok(Self::Web),
            _ => Err(UnknownPlatform(s.to_owned())),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_platform_and_language_names() {
        assert_eq!("iOS".parse::<Platform>().unwrap(), Platform::Ios);
        assert_eq!("compose".parse::<Platform>().unwrap(), Platform::Android);
        assert_eq!("vue".parse::<Platform>().unwrap(), Platform::Web);
        assert!("flutter".parse::<Platform>().is_err());
    }

    #[test]
    fn every_platform_names_its_files() {
        for p in Platform::ALL {
            assert!(p.source_extension().ends_with(p.output_extension()));
            assert!(p.min_touch_target() >= 44.0);
        }
    }
}
