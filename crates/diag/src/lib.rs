//! Diagnostics shared by every Weft surface: the CLI, the build plugins, the language server
//! and the browser playground all report through these types, so an error reads the same
//! wherever a developer meets it.
//!
//! A diagnostic names the line, explains the rule in plain English, and suggests the fix.
//! [`Code`] is the registry: one row per rule, carrying the long form `weft explain` prints.

mod code;
mod diagnostic;
mod render;
mod span;
mod suggest;

pub use code::{Code, UnknownCode};
pub use diagnostic::{Diagnostic, Label, Severity};
pub use render::{Color, Sources, explain, render, wrap};
pub use span::{LineCol, SourceFile, Span};
pub use suggest::{closest, did_you_mean, distance};

/// A growing list of diagnostics, with the source text needed to render them.
#[derive(Clone, Debug, Default)]
pub struct Report {
    diagnostics: Vec<Diagnostic>,
    sources: Sources,
}

impl Report {
    /// An empty report.
    pub fn new() -> Self {
        Self::default()
    }

    /// Remember a source file so diagnostics pointing into it can quote their lines.
    pub fn add_source(&mut self, file: SourceFile) {
        self.sources.insert(file);
    }

    /// Record one diagnostic.
    pub fn push(&mut self, diagnostic: Diagnostic) {
        self.diagnostics.push(diagnostic);
    }

    /// Record many diagnostics.
    pub fn extend(&mut self, diagnostics: impl IntoIterator<Item = Diagnostic>) {
        self.diagnostics.extend(diagnostics);
    }

    /// Everything recorded so far.
    pub fn diagnostics(&self) -> &[Diagnostic] {
        &self.diagnostics
    }

    /// The files available for quoting.
    pub fn sources(&self) -> &Sources {
        &self.sources
    }

    /// How many recorded diagnostics stop the build.
    pub fn error_count(&self) -> usize {
        self.diagnostics.iter().filter(|d| d.is_error()).count()
    }

    /// How many recorded diagnostics are warnings.
    pub fn warning_count(&self) -> usize {
        self.diagnostics
            .iter()
            .filter(|d| d.severity == Severity::Warning)
            .count()
    }

    /// Whether anything recorded stops the build.
    pub fn has_errors(&self) -> bool {
        self.diagnostics.iter().any(Diagnostic::is_error)
    }

    /// Whether nothing was recorded.
    pub fn is_empty(&self) -> bool {
        self.diagnostics.is_empty()
    }

    /// Take everything from `other`, including its sources.
    pub fn absorb(&mut self, other: Report) {
        let Report {
            diagnostics,
            sources,
        } = other;
        self.diagnostics.extend(diagnostics);
        for path in sources.paths() {
            if let Some(file) = sources.get(path) {
                self.sources.insert(file.clone());
            }
        }
    }

    /// Render everything recorded, most serious first within each file.
    pub fn render(&self, color: Color, tty: bool) -> String {
        let mut ordered: Vec<&Diagnostic> = self.diagnostics.iter().collect();
        ordered.sort_by_key(|d| {
            (
                d.file().map(Path::to_path_buf),
                d.primary.as_ref().map_or(0, |l| l.span.start),
                std::cmp::Reverse(d.severity),
            )
        });
        let owned: Vec<Diagnostic> = ordered.into_iter().cloned().collect();
        render(&owned, &self.sources, color, tty)
    }

    /// A one-line summary, such as `2 errors, 1 warning`.
    pub fn summary(&self) -> String {
        let errors = self.error_count();
        let warnings = self.warning_count();
        let mut parts = Vec::new();
        if errors > 0 {
            parts.push(format!("{errors} error{}", plural(errors)));
        }
        if warnings > 0 {
            parts.push(format!("{warnings} warning{}", plural(warnings)));
        }
        if parts.is_empty() {
            "no problems".to_owned()
        } else {
            parts.join(", ")
        }
    }
}

fn plural(n: usize) -> &'static str {
    if n == 1 { "" } else { "s" }
}

use std::path::Path;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_and_summarises() {
        let mut r = Report::new();
        assert!(r.is_empty());
        assert_eq!(r.summary(), "no problems");
        r.push(Diagnostic::error(Code::RawHtmlTag));
        r.push(Diagnostic::error(Code::UnknownDirective));
        r.push(Diagnostic::warning(Code::PhoneOnlyComponent));
        assert_eq!(r.error_count(), 2);
        assert_eq!(r.warning_count(), 1);
        assert_eq!(r.summary(), "2 errors, 1 warning");
        assert!(r.has_errors());
    }

    #[test]
    fn absorbs_another_reports_sources() {
        let mut a = Report::new();
        let mut b = Report::new();
        b.add_source(SourceFile::new(
            "b.ui.vue",
            "<template>\n  <Text>hi</Text>\n</template>\n",
        ));
        b.push(Diagnostic::error(Code::RawHtmlTag).at("b.ui.vue", Span::new(13, 17), "here"));
        a.absorb(b);
        let text = a.render(Color::Never, false);
        assert!(text.contains("b.ui.vue:2:3"), "{text}");
    }
}
