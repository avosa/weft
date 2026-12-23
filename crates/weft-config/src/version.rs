//! Toolchain versions: a dotted number, or `auto` to read it from the project.

use std::cmp::Ordering;
use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Serialize};

/// A dotted version, with the parts the project actually wrote.
///
/// `17` and `17.0` compare equal; both print the way they were written, so a config round-trips
/// without churn.
#[derive(Clone, Debug, Eq, Serialize, Deserialize)]
#[serde(try_from = "Written", into = "String")]
pub struct Version {
    parts: Vec<u32>,
    text: String,
}

impl Version {
    /// A version from its parts, such as `[6, 4]`.
    pub fn from_parts(parts: impl IntoIterator<Item = u32>) -> Self {
        let parts: Vec<u32> = parts.into_iter().collect();
        let text = parts
            .iter()
            .map(u32::to_string)
            .collect::<Vec<_>>()
            .join(".");
        Self { parts, text }
    }

    /// The first part, which every supported toolchain treats as its major.
    pub fn major(&self) -> u32 {
        self.parts.first().copied().unwrap_or(0)
    }

    /// The second part, or zero.
    pub fn minor(&self) -> u32 {
        self.parts.get(1).copied().unwrap_or(0)
    }

    /// The third part, or zero.
    pub fn patch(&self) -> u32 {
        self.parts.get(2).copied().unwrap_or(0)
    }

    /// The version exactly as it was written.
    pub fn as_str(&self) -> &str {
        &self.text
    }

    /// Whether this version is at least `other`.
    pub fn at_least(&self, other: &Self) -> bool {
        *self >= *other
    }

    /// The same version with only its first `parts` numbers, so `8.1.3` reads as `8` against a
    /// bound written to one number.
    pub fn truncated(&self, parts: usize) -> Self {
        Self::from_parts(self.parts.iter().copied().take(parts.max(1)))
    }

    /// How many numbers the version was written with.
    pub fn precision(&self) -> usize {
        self.parts.len()
    }
}

impl PartialEq for Version {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}

impl Ord for Version {
    fn cmp(&self, other: &Self) -> Ordering {
        let len = self.parts.len().max(other.parts.len());
        for i in 0..len {
            let a = self.parts.get(i).copied().unwrap_or(0);
            let b = other.parts.get(i).copied().unwrap_or(0);
            match a.cmp(&b) {
                Ordering::Equal => {}
                other => return other,
            }
        }
        Ordering::Equal
    }
}

impl PartialOrd for Version {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl std::hash::Hash for Version {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        // Hash the normalised form so `17` and `17.0` land in the same bucket as they compare.
        let mut parts = self.parts.clone();
        while parts.last() == Some(&0) {
            parts.pop();
        }
        parts.hash(state);
    }
}

impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.text)
    }
}

/// Text that is not a dotted version.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BadVersion(pub String);

impl fmt::Display for BadVersion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "`{}` is not a version such as 6.4 or 17", self.0)
    }
}

impl std::error::Error for BadVersion {}

impl FromStr for Version {
    type Err = BadVersion;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let trimmed = s.trim();
        if trimmed.is_empty() {
            return Err(BadVersion(s.to_owned()));
        }
        let mut parts = Vec::new();
        for part in trimmed.split('.') {
            // A trailing qualifier such as `3.6.0-rc.1` keeps only the numbers Weft compares,
            // and stops there, so a release candidate sorts alongside the release it precedes.
            let digits: String = part.chars().take_while(char::is_ascii_digit).collect();
            if digits.is_empty() {
                break;
            }
            let truncated = digits.len() != part.len();
            parts.push(digits.parse().map_err(|_| BadVersion(s.to_owned()))?);
            if truncated {
                break;
            }
        }
        if parts.is_empty() {
            return Err(BadVersion(s.to_owned()));
        }
        Ok(Self {
            parts,
            text: trimmed.to_owned(),
        })
    }
}

/// A version as TOML or JSON holds it: `"17"`, or the bare number `17` a team writes for an
/// operating system level.
#[derive(Deserialize)]
#[serde(untagged)]
pub enum Written {
    /// Written as text.
    Text(String),
    /// Written as a whole number.
    Whole(u64),
    /// Written as a fraction, which `3.5` is in TOML.
    Fraction(f64),
}

impl TryFrom<Written> for Version {
    type Error = BadVersion;

    fn try_from(written: Written) -> Result<Self, Self::Error> {
        match written {
            Written::Text(text) => text.parse(),
            Written::Whole(number) => number.to_string().parse(),
            Written::Fraction(number) => format!("{number}").parse(),
        }
    }
}

impl TryFrom<String> for Version {
    type Error = BadVersion;

    fn try_from(s: String) -> Result<Self, Self::Error> {
        s.parse()
    }
}

impl From<Version> for String {
    fn from(v: Version) -> Self {
        v.text
    }
}

/// A version a team pins, or `auto` for one Weft reads out of the project.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "Written", into = "String")]
pub enum Pin {
    /// Read the version from the project's own files.
    #[default]
    Auto,
    /// Use exactly this version.
    Fixed(Version),
}

impl Pin {
    /// The pinned version, or `None` when it is still to be detected.
    pub fn fixed(&self) -> Option<&Version> {
        match self {
            Self::Auto => None,
            Self::Fixed(v) => Some(v),
        }
    }

    /// Whether the version is read from the project.
    pub fn is_auto(&self) -> bool {
        matches!(self, Self::Auto)
    }
}

impl fmt::Display for Pin {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Auto => f.write_str("auto"),
            Self::Fixed(v) => fmt::Display::fmt(v, f),
        }
    }
}

impl FromStr for Pin {
    type Err = BadVersion;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if s.trim().eq_ignore_ascii_case("auto") {
            return Ok(Self::Auto);
        }
        s.parse().map(Self::Fixed)
    }
}

impl TryFrom<Written> for Pin {
    type Error = BadVersion;

    fn try_from(written: Written) -> Result<Self, Self::Error> {
        match written {
            Written::Text(text) => text.parse(),
            other => Version::try_from(other).map(Pin::Fixed),
        }
    }
}

impl From<Pin> for String {
    fn from(p: Pin) -> Self {
        p.to_string()
    }
}

/// The range of a toolchain one Weft release supports: the current stable and the previous major.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Supported {
    /// The oldest version this Weft release generates for.
    pub oldest: Version,
    /// The newest stable version this Weft release generates for.
    pub newest: Version,
}

impl Supported {
    /// A range from two dotted versions.
    ///
    /// # Panics
    /// Panics if either string is not a version, which would be a bug in Weft's own table.
    pub fn new(oldest: &str, newest: &str) -> Self {
        Self {
            oldest: oldest
                .parse()
                .expect("Weft's own version table is well formed"),
            newest: newest
                .parse()
                .expect("Weft's own version table is well formed"),
        }
    }

    /// Whether `version` falls inside the range.
    ///
    /// Each bound is compared at the precision it was written with, so a range of `6.3` to `6.4`
    /// accepts every `6.4.x` patch and every `6.3.x`, and rejects `6.2.9` and `7.0`.
    pub fn accepts(&self, version: &Version) -> bool {
        version.truncated(self.oldest.precision()) >= self.oldest
            && version.truncated(self.newest.precision()) <= self.newest
    }
}

impl fmt::Display for Supported {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} to {}", self.oldest, self.newest)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compares_by_number_and_prints_what_was_written() {
        let a: Version = "17".parse().unwrap();
        let b: Version = "17.0".parse().unwrap();
        assert_eq!(a, b);
        assert_eq!(a.as_str(), "17");
        assert_eq!(b.as_str(), "17.0");
        assert!("6.4".parse::<Version>().unwrap() > "6.3.9".parse().unwrap());
        assert!("2.5.0".parse::<Version>().unwrap() > "2.4.21".parse().unwrap());
    }

    #[test]
    fn keeps_the_numbers_from_a_prerelease() {
        let rc: Version = "3.6.0-rc.1".parse().unwrap();
        assert_eq!(rc.major(), 3);
        assert_eq!(rc.minor(), 6);
        assert_eq!(rc.patch(), 0);
        assert_eq!(rc.as_str(), "3.6.0-rc.1");
    }

    #[test]
    fn rejects_text_that_is_not_a_version() {
        assert!("".parse::<Version>().is_err());
        assert!("latest".parse::<Version>().is_err());
    }

    #[test]
    fn reads_auto_as_a_pin() {
        assert_eq!("auto".parse::<Pin>().unwrap(), Pin::Auto);
        assert!("AUTO".parse::<Pin>().unwrap().is_auto());
        assert_eq!(
            "3.5".parse::<Pin>().unwrap().fixed().unwrap().as_str(),
            "3.5"
        );
    }

    #[test]
    fn a_range_covers_the_previous_major() {
        let range = Supported::new("6.3", "6.4");
        assert!(range.accepts(&"6.3.3".parse().unwrap()));
        assert!(range.accepts(&"6.4".parse().unwrap()));
        assert!(range.accepts(&"6.4.2".parse().unwrap()));
        assert!(!range.accepts(&"6.5".parse().unwrap()));
        assert!(!range.accepts(&"6.2".parse().unwrap()));
        assert_eq!(range.to_string(), "6.3 to 6.4");
    }

    #[test]
    fn a_bare_number_reads_as_a_version() {
        let targets: toml::Table =
            toml::from_str("ios_min = 17\nvue = 3.5\nkotlin = \"2.5.0\"\n").unwrap();
        let read = |key: &str| {
            targets[key]
                .clone()
                .try_into()
                .map(|v: Version| v.to_string())
                .unwrap()
        };
        assert_eq!(read("ios_min"), "17");
        assert_eq!(read("vue"), "3.5");
        assert_eq!(read("kotlin"), "2.5.0");
    }

    #[test]
    fn equal_versions_hash_alike() {
        use std::collections::HashSet;
        let mut set = HashSet::new();
        set.insert("17".parse::<Version>().unwrap());
        assert!(set.contains(&"17.0.0".parse::<Version>().unwrap()));
    }
}
