//! Printing diagnostics and command-level failures, so every subcommand reports alike.

use std::io::{IsTerminal as _, Write as _};

use weft_diag::{Color, Report};

/// Whether standard output is a terminal, which decides automatic colour.
pub fn stdout_is_terminal() -> bool {
    std::io::stdout().is_terminal()
}

/// Print everything a report holds, then its one-line summary.
///
/// Returns `true` when the report holds an error, so the caller can set an exit code.
pub fn print(report: &Report, color: Color) -> bool {
    if !report.is_empty() {
        eprint!("{}", report.render(color, std::io::stderr().is_terminal()));
        eprintln!();
        eprintln!("{}", report.summary());
    }
    report.has_errors()
}

/// Print a failure that is not about a source file, such as a bad argument.
pub fn fail(message: &str, help: &str) {
    eprintln!("error: {message}");
    eprintln!("help: {help}");
}

/// Print a line confirming what a command did.
///
/// A closed pipe, which is what `weft targets | head` leaves behind, ends the output quietly
/// rather than panicking the way `println!` would.
pub fn done(message: &str) {
    let mut out = std::io::stdout().lock();
    if writeln!(out, "{message}").is_err() {
        // Nothing is reading any more, so there is nothing left to say.
        std::process::exit(0);
    }
}
