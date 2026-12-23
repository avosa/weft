//! `weft.lock`: the pinned Weft version, IR version and resolved toolchain profile, so every
//! laptop and CI machine generates identical code.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::config::Config;
use crate::supported::Tool;
use crate::version::Version;

/// Everything `weft.lock` holds.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Lock {
    /// The Weft release that wrote this lock.
    pub weft: String,
    /// The IR schema version that release emits.
    pub ir: u32,
    /// A digest of the configuration the resolved profile was taken from.
    pub config_digest: String,
    /// The versions each `auto` resolved to, keyed by the `[targets]` key.
    pub resolved: BTreeMap<String, String>,
    /// The digest of the released binary for each host triple, where a team pins them.
    ///
    /// A pin here is what `tools/weft-sync` checks the archive against, instead of trusting the
    /// digest published beside it. Weft never writes these itself: a release cannot know its own
    /// digest, so pinning one is a decision a team makes after a release exists.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub binaries: BTreeMap<String, String>,
}

impl Lock {
    /// A lock for `config` as resolved by this Weft release.
    pub fn new(weft: &str, ir: u32, config: &Config, resolved: &[(Tool, Version)]) -> Self {
        Self {
            weft: weft.to_owned(),
            ir,
            config_digest: digest(config),
            resolved: resolved
                .iter()
                .map(|(tool, version)| (tool.key().to_owned(), version.to_string()))
                .collect(),
            binaries: BTreeMap::new(),
        }
    }

    /// Whether the lock was written from this configuration.
    pub fn matches(&self, config: &Config) -> bool {
        self.config_digest == digest(config)
    }

    /// The digest a team pinned for one host triple, if they pinned one.
    pub fn binary(&self, triple: &str) -> Option<&str> {
        self.binaries.get(triple).map(String::as_str)
    }

    /// Keep the digests an existing lock pinned, which a rewrite must never drop.
    pub fn keep_binaries(&mut self, previous: &Self) {
        self.binaries.clone_from(&previous.binaries);
    }

    /// The version a toolchain resolved to, if the lock records one.
    pub fn resolved(&self, tool: Tool) -> Option<Version> {
        self.resolved.get(tool.key()).and_then(|v| v.parse().ok())
    }

    /// The lock as TOML.
    pub fn to_toml(&self) -> String {
        let body = toml::to_string_pretty(self).unwrap_or_default();
        format!("# Written by Weft. Commit this file; edit weft.config instead.\n{body}")
    }
}

/// A stable digest of a configuration, used to notice that the lock has gone out of date.
///
/// FNV-1a over the canonical TOML: the same configuration always produces the same digest, on
/// every machine, with no dependency to pin.
pub fn digest(config: &Config) -> String {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in config.to_toml().bytes() {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    format!("fnv1a64:{hash:016x}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_lock_matches_the_config_it_came_from() {
        let config = Config::default();
        let lock = Lock::new(
            "0.0.0",
            1,
            &config,
            &[(Tool::Swift, "6.3.3".parse().unwrap())],
        );
        assert!(lock.matches(&config));
        assert_eq!(lock.resolved(Tool::Swift).unwrap().as_str(), "6.3.3");
        assert_eq!(lock.resolved(Tool::Kotlin), None);
    }

    #[test]
    fn a_changed_config_stops_matching() {
        let config = Config::default();
        let lock = Lock::new("0.0.0", 1, &config, &[]);
        let mut changed = config.clone();
        changed.targets.vue_vapor = true;
        assert!(!lock.matches(&changed));
    }

    #[test]
    fn the_digest_is_stable_across_runs() {
        let config = Config::default();
        assert_eq!(digest(&config), digest(&config.clone()));
        assert!(digest(&config).starts_with("fnv1a64:"));
    }

    #[test]
    fn round_trips_through_toml() {
        let lock = Lock::new(
            "0.0.0",
            1,
            &Config::default(),
            &[(Tool::Vue, "3.5".parse().unwrap())],
        );
        let back: Lock = toml::from_str(&lock.to_toml()).unwrap();
        assert_eq!(lock, back);
    }
}
