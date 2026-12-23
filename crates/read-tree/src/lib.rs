//! What the `SwiftUI` and Compose readers share.
//!
//! Both read a declarative language whose view tree is a nest of calls with trailing blocks, so
//! both walk a tree-sitter tree the same way: find the component, read its parameters, then read
//! the calls in its body. The differences are spellings, and they live in the readers.

mod cursor;
mod scope;

pub use cursor::{Cursor, Node};
pub use scope::{Declared, Scope};

use diag::{Code, Diagnostic, Span};

/// Report that a file's own language rejected it, so nothing downstream guesses.
pub fn syntax_error(path: &std::path::Path, span: Span, what: &str) -> Diagnostic {
    Diagnostic::error(Code::SyntaxError)
        .message(format!("this {what} could not be parsed"))
        .at(path, span, "here")
        .help("fix the syntax error first; Weft never reached its own rules")
}

/// Report something the subset does not take, naming what would have worked.
pub fn outside_subset(path: &std::path::Path, span: Span, what: &str, instead: &str) -> Diagnostic {
    Diagnostic::error(Code::UnsupportedExpression)
        .message(format!("`{what}` is outside the Weft subset"))
        .at(path, span, "here")
        .help(instead.to_owned())
}
