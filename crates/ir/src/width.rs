//! Width classes, and values that vary by them.
//!
//! One set of five classes on all three platforms, measured in density-independent units: `dp`
//! on Android, points on iOS, CSS pixels on web. A class describes the space available, never
//! the device, so split screen, multi-window and a resized browser tab all change class while
//! the app runs.

use std::collections::BTreeMap;
use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Serialize};

/// How much width a component has been given.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum WidthClass {
    /// Under 600: phones in portrait, and iPad split-screen slices.
    Compact,
    /// 600 to 839: tablets in portrait, unfolded foldables, narrow browser windows.
    Medium,
    /// 840 to 1199: tablets in landscape, iPad full screen, small laptop windows.
    Expanded,
    /// 1200 to 1599: large tablets and laptop browsers.
    Large,
    /// 1600 and up: desktop monitors.
    XLarge,
}

impl WidthClass {
    /// Every class, smallest first.
    pub const ALL: [WidthClass; 5] = [
        WidthClass::Compact,
        WidthClass::Medium,
        WidthClass::Expanded,
        WidthClass::Large,
        WidthClass::XLarge,
    ];

    /// The classes previews and snapshot tests must cover at a minimum.
    pub const REQUIRED: [WidthClass; 4] = [
        WidthClass::Compact,
        WidthClass::Medium,
        WidthClass::Expanded,
        WidthClass::Large,
    ];

    /// The smallest width, in density-independent units, that falls in this class.
    pub const fn min_width(self) -> u32 {
        match self {
            Self::Compact => 0,
            Self::Medium => 600,
            Self::Expanded => 840,
            Self::Large => 1200,
            Self::XLarge => 1600,
        }
    }

    /// The largest width in this class, or `None` for the open-ended top class.
    pub const fn max_width(self) -> Option<u32> {
        match self {
            Self::Compact => Some(599),
            Self::Medium => Some(839),
            Self::Expanded => Some(1199),
            Self::Large => Some(1599),
            Self::XLarge => None,
        }
    }

    /// A representative width to render a preview or a snapshot at.
    pub const fn preview_width(self) -> u32 {
        match self {
            Self::Compact => 390,
            Self::Medium => 744,
            Self::Expanded => 1024,
            Self::Large => 1366,
            Self::XLarge => 1920,
        }
    }

    /// The class a width falls in.
    pub fn of_width(width: u32) -> Self {
        Self::ALL
            .into_iter()
            .rev()
            .find(|c| width >= c.min_width())
            .unwrap_or(Self::Compact)
    }

    /// The name used in configuration, templates and previews.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Compact => "compact",
            Self::Medium => "medium",
            Self::Expanded => "expanded",
            Self::Large => "large",
            Self::XLarge => "xlarge",
        }
    }

    /// The next smaller class, which an unspecified value inherits from.
    pub const fn smaller(self) -> Option<Self> {
        match self {
            Self::Compact => None,
            Self::Medium => Some(Self::Compact),
            Self::Expanded => Some(Self::Medium),
            Self::Large => Some(Self::Expanded),
            Self::XLarge => Some(Self::Large),
        }
    }

    /// Whether iOS reports this class as its regular horizontal size class.
    ///
    /// iOS has two size classes, so Weft stores real widths and splits regular by actual width.
    pub const fn is_ios_regular(self) -> bool {
        !matches!(self, Self::Compact)
    }
}

impl fmt::Display for WidthClass {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// A name that is not one of the five classes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnknownWidthClass(pub String);

impl fmt::Display for UnknownWidthClass {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "`{}` is not compact, medium, expanded, large or xlarge",
            self.0
        )
    }
}

impl std::error::Error for UnknownWidthClass {}

impl FromStr for WidthClass {
    type Err = UnknownWidthClass;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .into_iter()
            .find(|c| c.as_str().eq_ignore_ascii_case(s))
            .ok_or_else(|| UnknownWidthClass(s.to_owned()))
    }
}

/// A value that may differ by width class.
///
/// Values are mobile-first: a class that is not given inherits the next smaller one, so a
/// component always draws at every width even when its author only thought about the phone.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Responsive<T> {
    by_class: BTreeMap<WidthClass, T>,
}

impl<T> Responsive<T> {
    /// One value for every width class.
    pub fn uniform(value: T) -> Self {
        let mut by_class = BTreeMap::new();
        by_class.insert(WidthClass::Compact, value);
        Self { by_class }
    }

    /// A value per class, as written. The smallest class given becomes the base.
    pub fn from_classes(values: impl IntoIterator<Item = (WidthClass, T)>) -> Self {
        Self {
            by_class: values.into_iter().collect(),
        }
    }

    /// The value at `class`, inheriting from the next smaller class that has one.
    pub fn at(&self, class: WidthClass) -> Option<&T> {
        let mut current = Some(class);
        while let Some(c) = current {
            if let Some(value) = self.by_class.get(&c) {
                return Some(value);
            }
            current = c.smaller();
        }
        // Nothing at or below `class`: fall back to the smallest value that exists, so a value
        // written only for `expanded` still draws on a phone rather than vanishing.
        self.by_class.values().next()
    }

    /// The classes a value was written for, smallest first.
    pub fn classes(&self) -> impl Iterator<Item = WidthClass> + '_ {
        self.by_class.keys().copied()
    }

    /// Each written value with its class, smallest first.
    pub fn entries(&self) -> impl Iterator<Item = (WidthClass, &T)> {
        self.by_class.iter().map(|(c, v)| (*c, v))
    }

    /// Every written value, to change in place.
    pub fn values_mut(&mut self) -> impl Iterator<Item = &mut T> {
        self.by_class.values_mut()
    }

    /// Each written value with every class that resolves to it, smallest first.
    ///
    /// A class with nothing written for it inherits the next smaller one, so an emitter writing a
    /// case per written value has to know which classes that case covers. Writing only the
    /// classes that were written leaves the ones between them drawing nothing.
    pub fn groups(&self) -> Vec<(Vec<WidthClass>, &T)> {
        let mut out: Vec<(Vec<WidthClass>, &T)> = Vec::new();
        for class in WidthClass::ALL {
            let Some(value) = self.at(class) else {
                continue;
            };
            match out.last_mut() {
                Some((classes, found)) if std::ptr::eq(*found, value) => classes.push(class),
                _ => out.push((vec![class], value)),
            }
        }
        out
    }

    /// Whether the same value is used at every width.
    pub fn is_uniform(&self) -> bool {
        self.by_class.len() <= 1
    }

    /// The value every class falls back to, when there is one.
    pub fn base(&self) -> Option<&T> {
        self.by_class.values().next()
    }

    /// Whether no value was written at all.
    pub fn is_empty(&self) -> bool {
        self.by_class.is_empty()
    }

    /// Add or replace the value for one class.
    pub fn insert(&mut self, class: WidthClass, value: T) -> Option<T> {
        self.by_class.insert(class, value)
    }

    /// Apply `f` to every value, keeping the classes.
    pub fn map<U>(self, mut f: impl FnMut(T) -> U) -> Responsive<U> {
        Responsive {
            by_class: self.by_class.into_iter().map(|(c, v)| (c, f(v))).collect(),
        }
    }
}

impl<T> Default for Responsive<T> {
    fn default() -> Self {
        Self {
            by_class: BTreeMap::new(),
        }
    }
}

impl<T> From<T> for Responsive<T> {
    fn from(value: T) -> Self {
        Self::uniform(value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn breakpoints_follow_the_window_size_classes() {
        assert_eq!(WidthClass::of_width(0), WidthClass::Compact);
        assert_eq!(WidthClass::of_width(599), WidthClass::Compact);
        assert_eq!(WidthClass::of_width(600), WidthClass::Medium);
        assert_eq!(WidthClass::of_width(839), WidthClass::Medium);
        assert_eq!(WidthClass::of_width(840), WidthClass::Expanded);
        assert_eq!(WidthClass::of_width(1199), WidthClass::Expanded);
        assert_eq!(WidthClass::of_width(1200), WidthClass::Large);
        assert_eq!(WidthClass::of_width(1600), WidthClass::XLarge);
        assert_eq!(WidthClass::of_width(u32::MAX), WidthClass::XLarge);
    }

    #[test]
    fn every_class_covers_its_own_preview_width() {
        for class in WidthClass::ALL {
            assert_eq!(WidthClass::of_width(class.preview_width()), class);
            if let Some(max) = class.max_width() {
                assert_eq!(WidthClass::of_width(max), class);
            }
        }
    }

    #[test]
    fn classes_have_no_gap_between_them() {
        for pair in WidthClass::ALL.windows(2) {
            assert_eq!(pair[0].max_width().unwrap() + 1, pair[1].min_width());
        }
    }

    #[test]
    fn ios_reports_everything_above_compact_as_regular() {
        assert!(!WidthClass::Compact.is_ios_regular());
        assert!(WidthClass::ALL.iter().skip(1).all(|c| c.is_ios_regular()));
    }

    #[test]
    fn a_value_inherits_from_the_next_smaller_class() {
        let columns = Responsive::from_classes([
            (WidthClass::Compact, 1),
            (WidthClass::Medium, 2),
            (WidthClass::Expanded, 3),
        ]);
        assert_eq!(columns.at(WidthClass::Compact), Some(&1));
        assert_eq!(columns.at(WidthClass::Medium), Some(&2));
        assert_eq!(columns.at(WidthClass::Large), Some(&3));
        assert_eq!(columns.at(WidthClass::XLarge), Some(&3));
        assert!(!columns.is_uniform());
    }

    #[test]
    fn a_value_written_only_for_a_wide_class_still_draws_on_a_phone() {
        let gap = Responsive::from_classes([(WidthClass::Expanded, 24)]);
        assert_eq!(gap.at(WidthClass::Compact), Some(&24));
        assert_eq!(gap.at(WidthClass::XLarge), Some(&24));
    }

    #[test]
    fn an_empty_value_has_nothing_at_any_class() {
        let empty: Responsive<u32> = Responsive::default();
        assert!(empty.is_empty());
        assert_eq!(empty.at(WidthClass::Compact), None);
    }

    #[test]
    fn maps_values_and_keeps_classes() {
        let doubled = Responsive::from_classes([(WidthClass::Compact, 2), (WidthClass::Large, 5)])
            .map(|n| n * 2);
        assert_eq!(doubled.at(WidthClass::Compact), Some(&4));
        assert_eq!(doubled.at(WidthClass::XLarge), Some(&10));
    }

    #[test]
    fn reads_class_names_from_a_template() {
        assert_eq!(
            "expanded".parse::<WidthClass>().unwrap(),
            WidthClass::Expanded
        );
        assert_eq!("XLarge".parse::<WidthClass>().unwrap(), WidthClass::XLarge);
        assert!("phone".parse::<WidthClass>().is_err());
    }

    #[test]
    fn round_trips_through_json() {
        let value = Responsive::from_classes([(WidthClass::Medium, 2u32)]);
        let text = serde_json::to_string(&value).unwrap();
        assert_eq!(text, r#"{"medium":2}"#);
        let back: Responsive<u32> = serde_json::from_str(&text).unwrap();
        assert_eq!(back, value);
    }

    #[test]
    fn every_class_belongs_to_the_arm_it_inherits_from() {
        let value = Responsive::from_classes([
            (WidthClass::Compact, "narrow"),
            (WidthClass::Expanded, "wide"),
        ]);
        let groups = value.groups();
        assert_eq!(groups.len(), 2);
        assert_eq!(
            groups[0],
            (vec![WidthClass::Compact, WidthClass::Medium], &"narrow")
        );
        assert_eq!(
            groups[1],
            (
                vec![WidthClass::Expanded, WidthClass::Large, WidthClass::XLarge],
                &"wide"
            )
        );
        // Every class is covered exactly once, which is what makes a switch exhaustive.
        let covered: usize = groups.iter().map(|(classes, _)| classes.len()).sum();
        assert_eq!(covered, WidthClass::ALL.len());
    }

    #[test]
    fn one_value_everywhere_is_one_group() {
        let value = Responsive::uniform("only");
        assert_eq!(value.groups().len(), 1);
        assert_eq!(value.groups()[0].0.len(), WidthClass::ALL.len());
    }
}
