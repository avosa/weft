//! Writing a component back out as authoring source.
//!
//! An emitter writes code for an application to run; this writes code for a person to edit. The
//! difference matters in every detail: a token is `color.ink` rather than a resolved value, there
//! is no header saying the file is generated, and nothing about previews or width plumbing
//! appears, because a reader puts none of that in the IR.
//!
//! Every writer here round-trips: authoring a component and reading the result produces the same
//! IR it started from, which is what makes `weft import` safe and `weft transfer` honest.

mod compose;
mod expr;
mod swift;
mod vue;

use ir::{Component, Language};

pub use expr::Dialect;

/// Write `component` as source a person would author in `language`.
///
/// # Errors
///
/// Returns the languages Weft can write when it cannot write this one.
pub fn write(component: &Component, language: &Language) -> Result<String, String> {
    match language.as_str() {
        Language::VUE => Ok(vue::write(component)),
        Language::SWIFT => Ok(swift::write(component)),
        Language::COMPOSE => Ok(compose::write(component)),
        other => Err(format!(
            "nothing writes {other}; Weft writes {}",
            LANGUAGES.join(", ")
        )),
    }
}

/// Every language a component can be written back out in.
pub const LANGUAGES: [&str; 3] = [Language::VUE, Language::SWIFT, Language::COMPOSE];

/// The file extension a component of this language is written with.
///
/// # Errors
///
/// Returns the languages Weft can write when it cannot write this one.
pub fn extension(language: &Language) -> Result<&'static str, String> {
    match language.as_str() {
        Language::VUE => Ok("ui.vue"),
        Language::SWIFT => Ok("ui.swift"),
        Language::COMPOSE => Ok("ui.kt"),
        other => Err(format!(
            "nothing writes {other}; Weft writes {}",
            LANGUAGES.join(", ")
        )),
    }
}
