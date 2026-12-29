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
        if !along_its_shape(w, head, value, suffix) {
            w.line(format!("{head}{value}{suffix}"));
        }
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

/// One value broken along the shape it has: a chain breaks before each of its dots, a condition
/// before its branches. Both are how the same expression is written by hand, so generated source
/// reads the way the rest of the app does. False where the value is neither.
fn along_its_shape(w: &mut Writer, head: &str, value: &str, suffix: &str) -> bool {
    if let Some(dots) = chain_of(value) {
        w.line(format!("{head}{}", &value[..dots[0]]));
        w.indented(|w| {
            let last = dots.len() - 1;
            for (at, dot) in dots.iter().enumerate() {
                let end = if at == last {
                    value.len()
                } else {
                    dots[at + 1]
                };
                wide(
                    w,
                    "",
                    &value[*dot..end],
                    if at == last { suffix } else { "" },
                );
            }
        });
        return true;
    }
    if let Some((ask, yes, no)) = condition_of(value) {
        w.line(format!("{head}{ask}"));
        w.indented(|w| {
            wide(w, "? ", &yes, "");
            wide(w, ": ", &no, suffix);
        });
        return true;
    }
    false
}

/// Where a chain's own dots are: the ones outside every bracket, each beginning a call rather
/// than a decimal point or a leading member. Nothing where no link carries a call, which is a path
/// rather than a chain and reads no better broken open.
fn chain_of(value: &str) -> Option<Vec<usize>> {
    let bytes = value.as_bytes();
    let mut dots = Vec::new();
    let mut depth = 0usize;
    for (at, c) in value.char_indices() {
        match c {
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => depth = depth.saturating_sub(1),
            // A dot between brackets belongs to what is inside them; one at the very start is the
            // leading member of a shorthand, not a link in a chain; one between digits is a number.
            '.' if depth == 0 && at > 0 && !bytes[at - 1].is_ascii_digit() => dots.push(at),
            _ => {}
        }
    }
    // A link has to carry a call, or this is a path — `WeftColor.lime` broken over two lines is
    // only a worse way to write it.
    if dots.is_empty() || !value[dots[0]..].contains('(') {
        return None;
    }
    Some(dots)
}

/// The three parts of a condition written inline — what is asked, and the two answers — where the
/// question mark and the colon are outside every bracket. Nothing where the value is not one.
fn condition_of(value: &str) -> Option<(String, String, String)> {
    let mut depth = 0usize;
    let mut ask: Option<usize> = None;
    for (at, c) in value.char_indices() {
        match c {
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => depth = depth.saturating_sub(1),
            '?' if depth == 0 && ask.is_none() => ask = Some(at),
            ':' if depth == 0 => {
                if let Some(mark) = ask {
                    return Some((
                        value[..mark].trim().to_owned(),
                        value[mark + 1..at].trim().to_owned(),
                        value[at + 1..].trim().to_owned(),
                    ));
                }
            }
            _ => {}
        }
    }
    None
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
    // One argument breaks too: a chain or a condition long enough to overrun the line is no more
    // readable for being the only thing between the brackets.
    let inner = &text[open + 1..close];
    let parts = split(inner).unwrap_or_else(|| vec![inner.trim().to_owned()]);
    parameters(
        w,
        &text[..=open],
        &parts,
        &format!("){}", &text[close + 1..]),
    );
}

/// A declaration whose constraints are what make it long: the type stays on its own line and the
/// clause takes the next, one constraint a line where even that does not read. Swift reads a
/// `where` on its own line, and a reader counts the constraints down the margin rather than across.
pub(crate) fn clause(
    w: &mut Writer,
    head: &str,
    clause: &str,
    close: &str,
    body: impl FnOnce(&mut Writer),
) {
    let one = format!("{head} {clause} {close}");
    if w.depth() * 4 + one.len() <= WIDE {
        w.line(one);
    } else {
        w.line(head);
        w.indented(|w| {
            let parts = split(clause).unwrap_or_else(|| vec![clause.trim().to_owned()]);
            if w.depth() * 4 + clause.len() + close.len() < WIDE || parts.len() < 2 {
                w.line(format!("{clause} {close}"));
                return;
            }
            let last = parts.len() - 1;
            for (at, part) in parts.iter().enumerate() {
                let tail = if at == last {
                    format!(" {close}")
                } else {
                    ",".to_owned()
                };
                w.line(format!("{part}{tail}"));
            }
        });
    }
    w.indented(body);
    w.line("}");
}

/// A block whose opening line is a call: the call breaks the way any other does, and the body is
/// written inside whatever it broke into.
pub(crate) fn block(w: &mut Writer, head: &str, close: &str, body: impl FnOnce(&mut Writer)) {
    call(w, head);
    w.indented(body);
    w.line(close);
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

#[cfg(test)]
mod tests {
    use super::*;

    /// A chain too long for one line breaks before each of its own dots, which is where a person
    /// writing the same animation by hand breaks it.
    #[test]
    fn breaks_a_chain_before_its_dots() {
        let mut w = Writer::spaces();
        call(
            &mut w,
            "withAnimation(.linear(duration: speaking ? WeftDuration.rippleQuick : WeftDuration.ripple).repeatForever(autoreverses: false).delay(WeftDuration.ripple * share)) {",
        );
        assert_eq!(
            w.finish(),
            concat!(
                "withAnimation(\n",
                "    .linear(duration: speaking ? WeftDuration.rippleQuick : WeftDuration.ripple)\n",
                "        .repeatForever(autoreverses: false)\n",
                "        .delay(WeftDuration.ripple * share)\n",
                ") {\n",
            )
        );
    }

    /// A condition too long for one line breaks before each answer, so which answer belongs to
    /// which question is read down the margin rather than counted across.
    #[test]
    fn breaks_a_condition_before_its_answers() {
        let mut w = Writer::spaces();
        call(
            &mut w,
            ".opacity(running ? (turn < 0.3 ? 0.55 + turn * 1.5 : (turn < 0.6 ? 1 - (turn - 0.3) * 1.5 : 0.55)) : 0.2 + weftShare(share) * 0.8)",
        );
        assert_eq!(
            w.finish(),
            concat!(
                ".opacity(\n",
                "    running\n",
                "        ? (turn < 0.3 ? 0.55 + turn * 1.5 : (turn < 0.6 ? 1 - (turn - 0.3) * 1.5 : 0.55))\n",
                "        : 0.2 + weftShare(share) * 0.8\n",
                ")\n",
            )
        );
    }

    /// One link is a chain too: a shape and the stroke on it break apart the same way three
    /// links do, because the line is just as unreadable at one.
    #[test]
    fn breaks_a_chain_of_one_link() {
        let mut w = Writer::spaces();
        call(
            &mut w,
            ".overlay(RoundedRectangle(cornerRadius: WeftRadius.pill).stroke(speaking ? WeftColor.lime : WeftColor.ringQuiet, lineWidth: 2))",
        );
        assert_eq!(
            w.finish(),
            concat!(
                ".overlay(\n",
                "    RoundedRectangle(cornerRadius: WeftRadius.pill)\n",
                "        .stroke(speaking ? WeftColor.lime : WeftColor.ringQuiet, lineWidth: 2)\n",
                ")\n",
            )
        );
    }

    /// A path is not a chain: a name with a dot in it is one name, however long the line is.
    #[test]
    fn leaves_a_path_alone() {
        let mut w = Writer::spaces();
        call(
            &mut w,
            ".foregroundStyle(WeftColor.aVeryLongTokenNameIndeedThatGoesOnAndOnAndOnAndOnPastEveryWidthThisWrapperWouldEverAllowForOneSingleLine)",
        );
        assert_eq!(
            w.finish(),
            ".foregroundStyle(\n    WeftColor.aVeryLongTokenNameIndeedThatGoesOnAndOnAndOnAndOnPastEveryWidthThisWrapperWouldEverAllowForOneSingleLine\n)\n",
        );
    }

    /// A declaration long only because of its constraints puts the clause on its own line, which
    /// is where Swift reads one anyway.
    #[test]
    fn breaks_a_declaration_at_its_clause() {
        let mut w = Writer::spaces();
        clause(
            &mut w,
            "extension ConversationRow",
            "where Face == EmptyView, Mark == EmptyView, Seal == EmptyView, Badge == EmptyView, Camera == EmptyView",
            "{",
            |w| w.line("let x = 1"),
        );
        assert_eq!(
            w.finish(),
            concat!(
                "extension ConversationRow\n",
                "    where Face == EmptyView, Mark == EmptyView, Seal == EmptyView, Badge == EmptyView, Camera == EmptyView {\n",
                "    let x = 1\n",
                "}\n",
            )
        );
    }

    /// A number is not a chain, and a line that already reads is left exactly as it is.
    #[test]
    fn leaves_a_line_that_reads() {
        let mut w = Writer::spaces();
        call(&mut w, ".padding(.top, 12.5)");
        assert_eq!(w.finish(), ".padding(.top, 12.5)\n");
    }
}
