//! A diagnostic: what went wrong, where, and the fix that would have worked.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::code::Code;
use crate::span::Span;

/// How much a diagnostic matters.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Severity {
    /// Worth confirming, but the build continues.
    Note,
    /// The build continues, and something is probably wrong.
    Warning,
    /// The build stops.
    Error,
}

impl Severity {
    /// The word printed at the head of the diagnostic.
    pub const fn word(self) -> &'static str {
        match self {
            Self::Note => "note",
            Self::Warning => "warning",
            Self::Error => "error",
        }
    }
}

/// A span with a sentence about it.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Label {
    /// The file the span belongs to.
    pub file: PathBuf,
    /// The bytes the label underlines.
    pub span: Span,
    /// What to say about them.
    pub text: String,
}

impl Label {
    /// A label over `span` in `file`.
    pub fn new(file: impl Into<PathBuf>, span: Span, text: impl Into<String>) -> Self {
        Self {
            file: file.into(),
            span,
            text: text.into(),
        }
    }
}

/// One reported problem.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Diagnostic {
    /// Error or warning.
    pub severity: Severity,
    /// The stable code, so `weft explain` can say more.
    pub code: Code,
    /// The headline. Defaults to the code's own title.
    pub message: String,
    /// The span the headline is about.
    pub primary: Option<Label>,
    /// Further spans worth pointing at.
    pub secondary: Vec<Label>,
    /// The fix, named concretely.
    pub help: Option<String>,
    /// Background a reader may not have.
    pub note: Option<String>,
}

impl Diagnostic {
    /// An error carrying `code`, titled by the code itself.
    pub fn error(code: Code) -> Self {
        Self::new(Severity::Error, code)
    }

    /// A warning carrying `code`.
    pub fn warning(code: Code) -> Self {
        Self::new(Severity::Warning, code)
    }

    /// A note carrying `code`.
    pub fn note(code: Code) -> Self {
        Self::new(Severity::Note, code)
    }

    fn new(severity: Severity, code: Code) -> Self {
        Self {
            severity,
            code,
            message: code.title().to_owned(),
            primary: None,
            secondary: Vec::new(),
            help: None,
            note: None,
        }
    }

    /// Replace the headline with wording specific to this occurrence.
    #[must_use]
    pub fn message(mut self, message: impl Into<String>) -> Self {
        self.message = message.into();
        self
    }

    /// Point the headline at a span.
    #[must_use]
    pub fn at(mut self, file: impl Into<PathBuf>, span: Span, text: impl Into<String>) -> Self {
        self.primary = Some(Label::new(file, span, text));
        self
    }

    /// Point at another span that is part of the story.
    #[must_use]
    pub fn and(mut self, file: impl Into<PathBuf>, span: Span, text: impl Into<String>) -> Self {
        self.secondary.push(Label::new(file, span, text));
        self
    }

    /// Name the fix.
    #[must_use]
    pub fn help(mut self, help: impl Into<String>) -> Self {
        self.help = Some(help.into());
        self
    }

    /// Add background.
    #[must_use]
    pub fn with_note(mut self, note: impl Into<String>) -> Self {
        self.note = Some(note.into());
        self
    }

    /// Whether this diagnostic stops the build.
    pub fn is_error(&self) -> bool {
        self.severity == Severity::Error
    }

    /// The file the headline points at, if any.
    pub fn file(&self) -> Option<&Path> {
        self.primary.as_ref().map(|l| l.file.as_path())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn carries_the_codes_title_until_told_otherwise() {
        let d = Diagnostic::error(Code::RawHtmlTag);
        assert_eq!(d.message, Code::RawHtmlTag.title());
        let d = d.message("`<div>` is not a Weft primitive");
        assert_eq!(d.message, "`<div>` is not a Weft primitive");
        assert!(d.is_error());
    }
}
