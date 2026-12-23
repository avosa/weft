//! Rendering diagnostics for a terminal: the line, the caret, and the fix.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use crate::code::Code;
use crate::diagnostic::{Diagnostic, Label, Severity};
use crate::span::SourceFile;

/// Width the prose in a diagnostic wraps at.
const WRAP: usize = 92;

/// Whether to print ANSI colour.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Color {
    /// Colour when the stream is a terminal and `NO_COLOR` is unset.
    #[default]
    Auto,
    /// Always colour.
    Always,
    /// Never colour.
    Never,
}

impl Color {
    fn enabled(self, is_terminal: bool) -> bool {
        match self {
            Self::Always => true,
            Self::Never => false,
            Self::Auto => is_terminal && std::env::var_os("NO_COLOR").is_none(),
        }
    }
}

struct Paint(bool);

impl Paint {
    fn wrap(&self, code: &str, text: &str) -> String {
        if self.0 {
            format!("\u{1b}[{code}m{text}\u{1b}[0m")
        } else {
            text.to_owned()
        }
    }

    fn severity(&self, severity: Severity) -> String {
        let code = match severity {
            Severity::Error => "1;31",
            Severity::Warning => "1;33",
            Severity::Note => "1;36",
        };
        self.wrap(code, severity.word())
    }

    fn bold(&self, text: &str) -> String {
        self.wrap("1", text)
    }

    fn gutter(&self, text: &str) -> String {
        self.wrap("1;34", text)
    }

    fn caret(&self, severity: Severity, text: &str) -> String {
        let code = match severity {
            Severity::Error => "1;31",
            Severity::Warning => "1;33",
            Severity::Note => "1;36",
        };
        self.wrap(code, text)
    }
}

/// The source files a render needs to quote, keyed by the path diagnostics name.
#[derive(Clone, Debug, Default)]
pub struct Sources {
    files: BTreeMap<PathBuf, SourceFile>,
}

impl Sources {
    /// An empty map.
    pub fn new() -> Self {
        Self::default()
    }

    /// Remember a file so diagnostics pointing into it can quote its lines.
    pub fn insert(&mut self, file: SourceFile) {
        self.files.insert(file.path().to_path_buf(), file);
    }

    /// Remember `text` as the contents of `path`.
    pub fn add(&mut self, path: impl Into<PathBuf>, text: impl Into<String>) {
        let path = path.into();
        self.insert(SourceFile::new(path, text));
    }

    /// The file at `path`, if it was added.
    pub fn get(&self, path: &Path) -> Option<&SourceFile> {
        self.files.get(path)
    }

    /// How many files are known.
    pub fn len(&self) -> usize {
        self.files.len()
    }

    /// Whether no files are known.
    pub fn is_empty(&self) -> bool {
        self.files.is_empty()
    }
}

/// Render `diagnostics` as text, quoting lines from `sources`.
pub fn render(diagnostics: &[Diagnostic], sources: &Sources, color: Color, tty: bool) -> String {
    let paint = Paint(color.enabled(tty));
    let mut out = String::new();
    for (i, d) in diagnostics.iter().enumerate() {
        if i > 0 {
            out.push('\n');
        }
        render_one(&mut out, d, sources, &paint);
    }
    out
}

fn render_one(out: &mut String, d: &Diagnostic, sources: &Sources, paint: &Paint) {
    let head = format!("{}[{}]", paint.severity(d.severity), d.code);
    let _ = writeln!(out, "{head}: {}", paint.bold(&d.message));

    let width = gutter_width(d, sources);
    if let Some(label) = &d.primary {
        render_label(out, label, d.severity, sources, paint, width, true);
    }
    for label in &d.secondary {
        render_label(out, label, Severity::Note, sources, paint, width, false);
    }

    let pad = " ".repeat(width);
    if d.help.is_some() || d.note.is_some() {
        let _ = writeln!(out, "{pad} {}", paint.gutter("|"));
    }
    if let Some(help) = &d.help {
        write_prose(out, &paint.wrap("1;32", "help"), help, paint);
    }
    if let Some(note) = &d.note {
        write_prose(out, &paint.wrap("1;36", "note"), note, paint);
    }
    let _ = writeln!(
        out,
        "{pad} {} run `weft explain {}` for the long form",
        paint.gutter("="),
        d.code
    );
}

fn write_prose(out: &mut String, lead: &str, text: &str, _paint: &Paint) {
    let indent = " ".repeat(visible_len(lead) + 2);
    for (i, line) in wrap(text, WRAP - indent.len()).into_iter().enumerate() {
        if i == 0 {
            let _ = writeln!(out, "{lead}: {line}");
        } else {
            let _ = writeln!(out, "{indent}{line}");
        }
    }
}

fn gutter_width(d: &Diagnostic, sources: &Sources) -> usize {
    let mut width = 1;
    for label in d.primary.iter().chain(&d.secondary) {
        if let Some(file) = sources.get(&label.file) {
            let line = file.line_col(label.span.start).line;
            width = width.max(line.to_string().len());
        }
    }
    width
}

fn render_label(
    out: &mut String,
    label: &Label,
    severity: Severity,
    sources: &Sources,
    paint: &Paint,
    width: usize,
    primary: bool,
) {
    let pad = " ".repeat(width);
    let Some(file) = sources.get(&label.file) else {
        let _ = writeln!(out, "{pad}{} {}", paint.gutter("-->"), label.file.display());
        if !label.text.is_empty() {
            let _ = writeln!(out, "{pad} {} {}", paint.gutter("="), label.text);
        }
        return;
    };

    let start = file.line_col(label.span.start);
    let _ = writeln!(
        out,
        "{pad}{} {}:{}:{}",
        paint.gutter("-->"),
        label.file.display(),
        start.line,
        start.column
    );
    let _ = writeln!(out, "{pad} {}", paint.gutter("|"));

    let text = file.line_text(start.line);
    let number = format!("{:>width$}", start.line, width = width);
    let _ = writeln!(
        out,
        "{} {} {text}",
        paint.gutter(&number),
        paint.gutter("|")
    );

    // The caret spans the label, clamped to the line it starts on.
    let end = file.line_col(label.span.end);
    let columns = if end.line == start.line {
        usize::try_from(end.column.saturating_sub(start.column))
            .unwrap_or(1)
            .max(1)
    } else {
        text.chars()
            .count()
            .saturating_sub(usize::try_from(start.column).unwrap_or(1) - 1)
            .max(1)
    };
    let lead = " ".repeat(usize::try_from(start.column).unwrap_or(1) - 1);
    let mark = if primary { "^" } else { "-" }.repeat(columns);
    let _ = writeln!(
        out,
        "{pad} {} {lead}{} {}",
        paint.gutter("|"),
        paint.caret(severity, &mark),
        paint.caret(severity, &label.text)
    );
}

/// The long form `weft explain` prints for one code.
pub fn explain(code: Code, color: Color, tty: bool) -> String {
    let paint = Paint(color.enabled(tty));
    let mut out = String::new();
    let _ = writeln!(
        out,
        "{}: {}",
        paint.bold(&code.as_string()),
        paint.bold(code.title())
    );
    out.push('\n');
    for paragraph in code.explain().split("\n\n") {
        for line in wrap(paragraph, WRAP) {
            let _ = writeln!(out, "{line}");
        }
        out.push('\n');
    }
    out
}

/// Break `text` into lines no longer than `width`, keeping whole words together.
pub fn wrap(text: &str, width: usize) -> Vec<String> {
    let mut lines = Vec::new();
    for paragraph in text.split('\n') {
        let mut line = String::new();
        for word in paragraph.split_whitespace() {
            if !line.is_empty() && line.chars().count() + 1 + word.chars().count() > width {
                lines.push(std::mem::take(&mut line));
            }
            if !line.is_empty() {
                line.push(' ');
            }
            line.push_str(word);
        }
        lines.push(line);
    }
    if lines.len() > 1 {
        while lines.last().is_some_and(String::is_empty) {
            lines.pop();
        }
    }
    lines
}

fn visible_len(text: &str) -> usize {
    let mut len = 0;
    let mut in_escape = false;
    for ch in text.chars() {
        if in_escape {
            in_escape = ch != 'm';
        } else if ch == '\u{1b}' {
            in_escape = true;
        } else {
            len += 1;
        }
    }
    len
}

impl Sources {
    /// Every path that has been added.
    pub fn paths(&self) -> impl Iterator<Item = &Path> {
        self.files.keys().map(PathBuf::as_path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::span::Span;

    fn sources() -> Sources {
        let mut s = Sources::new();
        s.add(
            "components/PostCard.ui.vue",
            "<template>\n  <div class=\"row\" />\n</template>\n",
        );
        s
    }

    #[test]
    fn quotes_the_line_and_points_at_the_tag() {
        let d = Diagnostic::error(Code::RawHtmlTag)
            .message("`<div>` is not a Weft primitive")
            .at(
                "components/PostCard.ui.vue",
                Span::new(14, 17),
                "raw HTML tag",
            )
            .help("use `HStack`, or register one of your own components as an adapter");
        let text = render(&[d], &sources(), Color::Never, false);
        assert!(
            text.contains("error[E0200]: `<div>` is not a Weft primitive"),
            "{text}"
        );
        assert!(text.contains("components/PostCard.ui.vue:2:4"), "{text}");
        assert!(text.contains("  <div class=\"row\" />"), "{text}");
        assert!(text.contains("^^^ raw HTML tag"), "{text}");
        assert!(text.contains("help: use `HStack`"), "{text}");
        assert!(text.contains("weft explain E0200"), "{text}");
    }

    #[test]
    fn survives_a_file_it_was_never_given() {
        let d = Diagnostic::error(Code::ConfigMissing).at("weft.config", Span::ZERO, "looked here");
        let text = render(&[d], &Sources::new(), Color::Never, false);
        assert!(text.contains("weft.config"), "{text}");
    }

    #[test]
    fn colours_only_when_asked() {
        let d = Diagnostic::error(Code::RawHtmlTag).at(
            "components/PostCard.ui.vue",
            Span::new(14, 17),
            "here",
        );
        let plain = render(std::slice::from_ref(&d), &sources(), Color::Never, true);
        let painted = render(&[d], &sources(), Color::Always, false);
        assert!(!plain.contains('\u{1b}'));
        assert!(painted.contains('\u{1b}'));
    }

    #[test]
    fn wraps_without_breaking_words() {
        let lines = wrap("the quick brown fox jumps over the lazy dog", 12);
        assert!(lines.iter().all(|l| l.chars().count() <= 12), "{lines:?}");
        assert_eq!(
            lines.join(" "),
            "the quick brown fox jumps over the lazy dog"
        );
    }

    #[test]
    fn explains_every_code_without_panicking() {
        for code in Code::ALL {
            let text = explain(*code, Color::Never, false);
            assert!(text.contains(&code.as_string()), "{text}");
        }
    }
}
