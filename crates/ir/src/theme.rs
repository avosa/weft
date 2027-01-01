//! Light and dark, which every colour is reasoned about in before a component is called done.

use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Serialize};

/// Which appearance a value is for.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize,
)]
#[serde(rename_all = "lowercase")]
pub enum Theme {
    /// The light appearance, which a token file describes unless it says otherwise.
    #[default]
    Light,
    /// The dark appearance.
    Dark,
    /// The light appearance for a reader who asked for more contrast; a colour with no value
    /// here keeps its light one.
    #[serde(rename = "light-contrast")]
    LightContrast,
    /// The dark appearance for a reader who asked for more contrast; a colour with no value here
    /// keeps its dark one.
    #[serde(rename = "dark-contrast")]
    DarkContrast,
}

impl Theme {
    /// Both, in the order documentation lists them: the two appearances every colour is
    /// reasoned about in.
    pub const BOTH: [Theme; 2] = [Theme::Light, Theme::Dark];
    /// Every appearance, the two and their higher-contrast forms.
    pub const ALL: [Theme; 4] = [
        Theme::Light,
        Theme::Dark,
        Theme::LightContrast,
        Theme::DarkContrast,
    ];

    /// The appearance this one falls back to: itself for light and dark, the base for a
    /// contrast form.
    pub const fn base(self) -> Self {
        match self {
            Self::Light | Self::LightContrast => Self::Light,
            Self::Dark | Self::DarkContrast => Self::Dark,
        }
    }

    /// Whether this is a higher-contrast form.
    pub const fn is_contrast(self) -> bool {
        matches!(self, Self::LightContrast | Self::DarkContrast)
    }

    /// The name used in configuration and in generated file names.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Light => "light",
            Self::Dark => "dark",
            Self::LightContrast => "light-contrast",
            Self::DarkContrast => "dark-contrast",
        }
    }

    /// The other appearance.
    pub const fn other(self) -> Self {
        match self {
            Self::Light => Self::Dark,
            Self::Dark => Self::Light,
            Self::LightContrast => Self::DarkContrast,
            Self::DarkContrast => Self::LightContrast,
        }
    }
}

impl fmt::Display for Theme {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// A name that is neither light nor dark.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnknownTheme(pub String);

impl fmt::Display for UnknownTheme {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "`{}` is not light, dark, light-contrast or dark-contrast",
            self.0
        )
    }
}

impl std::error::Error for UnknownTheme {}

#[cfg(test)]
mod contrast_tests {
    use super::*;

    #[test]
    fn a_contrast_form_falls_back_to_its_base() {
        let mut themed = Themed::new(1, 2);
        assert_eq!(*themed.at(Theme::LightContrast), 1);
        assert_eq!(*themed.at(Theme::DarkContrast), 2);
        themed.set(Theme::DarkContrast, 3);
        assert_eq!(*themed.at(Theme::DarkContrast), 3);
        assert_eq!(themed.given(Theme::LightContrast), None);
        assert!(themed.has_contrast());
        assert_eq!("dark-contrast".parse::<Theme>(), Ok(Theme::DarkContrast));
        assert_eq!(Theme::DarkContrast.base(), Theme::Dark);
    }
}

impl FromStr for Theme {
    type Err = UnknownTheme;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .into_iter()
            .find(|t| t.as_str().eq_ignore_ascii_case(s))
            .ok_or_else(|| UnknownTheme(s.to_owned()))
    }
}

/// A value given for light, and for dark when it differs.
///
/// A value with no dark form is used in both, which is right for a length but almost never right
/// for a colour, so the token loader reports a colour that has only one.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Themed<T> {
    /// The light value, which is always present.
    pub light: T,
    /// The dark value, when it differs.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dark: Option<T>,
    /// The light value for a reader who asked for more contrast, when one was given.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub light_contrast: Option<T>,
    /// The dark value for a reader who asked for more contrast, when one was given.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dark_contrast: Option<T>,
}

impl<T> Themed<T> {
    /// One value used in both appearances.
    pub fn both(value: T) -> Self {
        Self {
            light: value,
            dark: None,
            light_contrast: None,
            dark_contrast: None,
        }
    }

    /// A value per appearance.
    pub fn new(light: T, dark: T) -> Self {
        Self {
            light,
            dark: Some(dark),
            light_contrast: None,
            dark_contrast: None,
        }
    }

    /// The value for `theme`.
    pub fn at(&self, theme: Theme) -> &T {
        match theme {
            Theme::Light => &self.light,
            Theme::Dark => self.dark.as_ref().unwrap_or(&self.light),
            Theme::LightContrast => self.light_contrast.as_ref().unwrap_or(&self.light),
            Theme::DarkContrast => self
                .dark_contrast
                .as_ref()
                .unwrap_or_else(|| self.at(Theme::Dark)),
        }
    }

    /// The value given for `theme` itself, with no falling back.
    pub fn given(&self, theme: Theme) -> Option<&T> {
        match theme {
            Theme::Light => Some(&self.light),
            Theme::Dark => self.dark.as_ref(),
            Theme::LightContrast => self.light_contrast.as_ref(),
            Theme::DarkContrast => self.dark_contrast.as_ref(),
        }
    }

    /// Whether either higher-contrast form was given.
    pub fn has_contrast(&self) -> bool {
        self.light_contrast.is_some() || self.dark_contrast.is_some()
    }

    /// Whether the same value is used in both appearances.
    pub fn is_uniform(&self) -> bool {
        self.dark.is_none()
    }

    /// Set the value for `theme`.
    pub fn set(&mut self, theme: Theme, value: T) {
        match theme {
            Theme::Light => self.light = value,
            Theme::Dark => self.dark = Some(value),
            Theme::LightContrast => self.light_contrast = Some(value),
            Theme::DarkContrast => self.dark_contrast = Some(value),
        }
    }

    /// Apply `f` to each value present.
    pub fn map<U>(self, mut f: impl FnMut(T) -> U) -> Themed<U> {
        Themed {
            light: f(self.light),
            dark: self.dark.map(&mut f),
            light_contrast: self.light_contrast.map(&mut f),
            dark_contrast: self.dark_contrast.map(f),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_single_value_serves_both_appearances() {
        let value = Themed::both(12);
        assert_eq!(*value.at(Theme::Light), 12);
        assert_eq!(*value.at(Theme::Dark), 12);
        assert!(value.is_uniform());
    }

    #[test]
    fn a_pair_keeps_them_apart() {
        let mut value = Themed::new("#ffffff", "#1c1c1e");
        assert_eq!(*value.at(Theme::Dark), "#1c1c1e");
        assert!(!value.is_uniform());
        value.set(Theme::Dark, "#000000");
        assert_eq!(*value.at(Theme::Dark), "#000000");
        value.set(Theme::Light, "#f2f2f7");
        assert_eq!(*value.at(Theme::Light), "#f2f2f7");
    }

    #[test]
    fn reads_theme_names() {
        assert_eq!("dark".parse::<Theme>().unwrap(), Theme::Dark);
        assert_eq!("LIGHT".parse::<Theme>().unwrap(), Theme::Light);
        assert!("sepia".parse::<Theme>().is_err());
        assert_eq!(Theme::Light.other(), Theme::Dark);
        assert_eq!(Theme::default(), Theme::Light);
    }

    #[test]
    fn maps_both_values() {
        let doubled = Themed::new(2, 5).map(|n| n * 2);
        assert_eq!(*doubled.at(Theme::Light), 4);
        assert_eq!(*doubled.at(Theme::Dark), 10);
    }
}
