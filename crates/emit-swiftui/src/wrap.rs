//! Breaking one generated line into lines a person, and a linter, can read.

use emit::Writer;

/// One declaration, written on one line where it reads on one, and one argument to a line where
/// it does not. Generated source is read and linted like anything else in the app.
pub(crate) fn declare(w: &mut Writer, head: &str, value: &str) {
    wide(w, head, value, "");
}

/// How wide a generated line is allowed to run before it is broken apart.
pub(crate) const WIDE: usize = 120;

/// One value, broken open as many times as it takes for each line to read. A call becomes its name
/// and one argument a line; a list becomes its bracket and one element a line.
pub(crate) fn wide(w: &mut Writer, head: &str, value: &str, suffix: &str) {
    if w.depth() * 4 + head.len() + value.len() + suffix.len() <= WIDE {
        w.line(format!("{head}{value}{suffix}"));
        return;
    }
    let Some((open, close, parts)) = parts_of(value) else {
        w.line(format!("{head}{value}{suffix}"));
        return;
    };
    w.line(format!("{head}{open}"));
    w.indented(|w| {
        let last = parts.len() - 1;
        for (at, part) in parts.iter().enumerate() {
            wide(w, "", part, if at == last { "" } else { "," });
        }
    });
    w.line(format!("{close}{suffix}"));
}

/// What a value opens with, what it closes with, and the parts between, split where the brackets
/// are even. Nothing where there is only one part, which would read no better broken open.
fn parts_of(value: &str) -> Option<(String, String, Vec<String>)> {
    let at = value.find(['(', '['])?;
    let bracket = value.as_bytes()[at];
    let closing = if bracket == b'(' { ')' } else { ']' };
    if !value.ends_with(closing) {
        return None;
    }
    let inner = &value[at + 1..value.len() - 1];
    let mut out = Vec::new();
    let mut depth = 0usize;
    let mut start = 0usize;
    for (where_, c) in inner.char_indices() {
        match c {
            '(' | '[' => depth += 1,
            ')' | ']' => depth = depth.saturating_sub(1),
            ',' if depth == 0 => {
                out.push(inner[start..where_].trim().to_owned());
                start = where_ + 1;
            }
            _ => {}
        }
    }
    out.push(inner[start..].trim().to_owned());
    if out.len() < 2 {
        return None;
    }
    Some((value[..=at].to_owned(), closing.to_string(), out))
}

/// A call or a signature: on one line where it reads on one, and one parameter to a line where it
/// does not, with what closes it on a line of its own.
pub(crate) fn parameters(w: &mut Writer, head: &str, parameters: &[String], close: &str) {
    let one = format!("{head}{}{close}", parameters.join(", "));
    if w.depth() * 4 + one.len() <= WIDE {
        w.line(one);
        return;
    }
    w.line(head);
    w.indented(|w| {
        let last = parameters.len().saturating_sub(1);
        for (at, parameter) in parameters.iter().enumerate() {
            wide(w, "", parameter, if at == last { "" } else { "," });
        }
    });
    w.line(close);
}

/// One call, with whatever follows its brackets kept on the closing line: `Name(a: 1) {` becomes
/// the name, one argument a line, and `) {`.
pub(crate) fn call(w: &mut Writer, text: &str) {
    if w.depth() * 4 + text.len() <= WIDE {
        w.line(text);
        return;
    }
    let Some(open) = text.find('(') else {
        w.line(text);
        return;
    };
    // The bracket that closes this call, not the last one in the line: what follows the call can
    // carry brackets of its own, as a trailing closure does.
    let Some(close) = closing(text, open) else {
        w.line(text);
        return;
    };
    let Some(parts) = split(&text[open + 1..close]) else {
        w.line(text);
        return;
    };
    parameters(
        w,
        &text[..=open],
        &parts,
        &format!("){}", &text[close + 1..]),
    );
}

/// A list of arguments, split where the brackets and braces are even. Nothing where there is only
/// one, which would read no better broken open.
fn split(inner: &str) -> Option<Vec<String>> {
    let mut out = Vec::new();
    let mut depth = 0usize;
    let mut start = 0usize;
    for (at, c) in inner.char_indices() {
        match c {
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => depth = depth.saturating_sub(1),
            ',' if depth == 0 => {
                out.push(inner[start..at].trim().to_owned());
                start = at + 1;
            }
            _ => {}
        }
    }
    out.push(inner[start..].trim().to_owned());
    if out.len() < 2 { None } else { Some(out) }
}

/// Where the bracket opened at this index closes, counting the ones between.
fn closing(text: &str, open: usize) -> Option<usize> {
    let mut depth = 0usize;
    for (at, c) in text.char_indices().skip(open) {
        match c {
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => {
                depth -= 1;
                if depth == 0 {
                    return Some(at);
                }
            }
            _ => {}
        }
    }
    None
}
