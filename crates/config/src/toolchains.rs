//! What a build's own emitters say, as plain data the core can hold.
//!
//! Which versions of Swift, of Kotlin or of Vue a release supports is an emitter's knowledge, and
//! the core has no reason to have heard of any of them. A build collects each emitter's own
//! declaration and hands it here, so adding a target adds a key without the compiler changing.

use std::collections::BTreeMap;

use std::path::{Path, PathBuf};

use crate::version::{Supported, Version};

/// One toolchain, with the range this build accepts and where `auto` reads it from.
#[derive(Clone, Debug)]
pub struct Toolchain {
    /// The range of versions this build generates for.
    pub supported: Supported,
    /// Where the version is read from when the project says `auto`.
    pub found_in: String,
    /// How to read it from the project when it says `auto`.
    pub detect: fn(&Path) -> Option<Version>,
    /// What the version is when a project says nothing and nothing is found, if anything.
    pub default_to: Option<Version>,
}

/// Every toolchain a build generates against, by its key in `[targets]`.
#[derive(Clone, Debug, Default)]
pub struct Toolchains {
    by_key: BTreeMap<String, Toolchain>,
}

impl Toolchains {
    /// Nothing declared, which is what a build with no emitter has.
    pub fn new() -> Self {
        Self::default()
    }

    /// Declare one toolchain. The first declaration of a key wins, so two targets sharing a
    /// language — an iOS target and a macOS one — share one version.
    pub fn declare(
        &mut self,
        key: impl Into<String>,
        oldest: &str,
        newest: &str,
        found_in: impl Into<String>,
        detect: fn(&Path) -> Option<Version>,
        default_to: &str,
    ) {
        self.by_key.entry(key.into()).or_insert_with(|| Toolchain {
            supported: Supported::new(oldest, newest),
            found_in: found_in.into(),
            detect,
            default_to: default_to.parse().ok(),
        });
    }

    /// Nothing to detect: the project either pins the version or has none.
    pub fn undetected(_root: &Path) -> Option<Version> {
        None
    }

    /// What is known about one key.
    pub fn get(&self, key: &str) -> Option<&Toolchain> {
        self.by_key.get(key)
    }

    /// Whether a version is one this build generates for. A key nothing declared is accepted:
    /// no emitter has an opinion about it, so the compiler has none either.
    pub fn accepts(&self, key: &str, version: &Version) -> bool {
        self.get(key)
            .is_none_or(|toolchain| toolchain.supported.accepts(version))
    }

    /// Every key, in order.
    pub fn keys(&self) -> impl Iterator<Item = &str> {
        self.by_key.keys().map(String::as_str)
    }

    /// Whether a range reads the right way round, for a build to check its own declarations.
    pub fn range(oldest: &str, newest: &str) -> bool {
        let supported = Supported::new(oldest, newest);
        supported.oldest <= supported.newest
    }

    /// Whether nothing is declared at all.
    pub fn is_empty(&self) -> bool {
        self.by_key.is_empty()
    }
}

/// Everything a build's emitters say that configuration needs before a project is read.
///
/// The compiler has no view on which versions of Swift a release supports or where a Gradle
/// module expects its generated Kotlin; the emitters do, and this is how what they say reaches a
/// project that mentions neither.
#[derive(Clone, Debug, Default)]
pub struct Defaults {
    /// The toolchains and their ranges.
    pub toolchains: Toolchains,
    /// Where each target's build expects generated source when a project places none, by target
    /// identifier.
    pub output: std::collections::BTreeMap<String, PathBuf>,
}

impl Defaults {
    /// Nothing declared, which is what a build with no emitter has.
    pub fn new() -> Self {
        Self::default()
    }

    /// Where a target writes when a project places it nowhere.
    pub fn output(&self, target: &str) -> Option<&PathBuf> {
        self.output.get(target)
    }
}
