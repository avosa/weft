//! Writing a Weft expression as TypeScript.

use emit::number;
use ir::{BinaryOp, Binding, Builtin, Expr, UnaryOp};

/// One expression as TypeScript, parenthesised only where precedence needs it.
pub fn write(expr: &Expr) -> String {
    write_as(expr, false)
}

/// One expression as it reads inside `<script setup>`, where a `ref` or a `computed` is a box
/// and its value is read through `.value`; a template unwraps them, a closure in the script
/// does not. A turn's trigger, a computed and a state's starting value all live there.
pub fn write_script(expr: &Expr) -> String {
    write_as(expr, true)
}

thread_local! {
    static IN_SCRIPT: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

fn write_as(expr: &Expr, script: bool) -> String {
    let was = IN_SCRIPT.with(|flag| flag.replace(script));
    let text = write_inner(expr);
    IN_SCRIPT.with(|flag| flag.set(was));
    text
}

fn write_inner(expr: &Expr) -> String {
    match expr {
        Expr::Text { value, .. } => single_quoted(value),
        Expr::Int { value, .. } => value.to_string(),
        Expr::Number { value, .. } => number(*value),
        Expr::Bool { value, .. } => value.to_string(),
        Expr::Nothing { .. } => "undefined".to_owned(),
        // A name from a fixed set, written as the word itself: the stylesheet and the call site
        // know which property it belongs to.
        Expr::Keyword { keyword, .. } => single_quoted(keyword),
        // A template counts the number itself; the loop carries each position beside it.
        Expr::Range { end, .. } => write_inner(end),
        Expr::List { items, .. } => format!(
            "[{}]",
            items.iter().map(write_inner).collect::<Vec<_>>().join(", ")
        ),
        // The browser answers for its own edges, which a stylesheet reads as a variable. The
        // variable is a string where it stands: a style binding is a JavaScript object, and a
        // bare `var(...)` there is a call to a function nobody wrote.
        Expr::Inset { edge, .. } => single_quoted(&format!("var(--weft-safe-{edge})")),
        // The value itself is declared beside the component, so where it is read it is a name.
        Expr::StillPreferred { .. } => "weftStillPreferred".to_owned(),
        // A loop is what a piece of state starts as, and the state is written with the
        // platform's own repeating animation; where it is read, it is read by its own name. This
        // is the value before the first turn, which is where a loop begins.
        Expr::Turn { .. } => "0".to_owned(),
        Expr::Translation { key, holes, .. } => {
            let key = single_quoted(key);
            if holes.is_empty() {
                format!("t({key})")
            } else {
                let filled: Vec<String> = holes
                    .iter()
                    .map(|(name, value)| format!("{name}: {}", write_inner(value)))
                    .collect();
                format!("t({key}, {{ {} }})", filled.join(", "))
            }
        }
        // A token inside an expression is the same custom property it is anywhere else: the
        // browser reads the variable, so there is nothing for a helper to look up at run time.
        Expr::Token { token, .. } => {
            format!("'var({})'", emit::TokenNames::custom_property(token))
        }
        Expr::Ref {
            binding,
            name,
            path,
            ..
        } => {
            let mut out = root(*binding, name);
            for part in path {
                out.push('.');
                out.push_str(part);
            }
            out
        }
        Expr::Index { list, index, .. } => format!("{}[{}]", nested(list, 9), write_inner(index)),
        Expr::Call {
            builtin,
            receiver,
            args,
            ..
        } => call(*builtin, receiver, args),
        Expr::Unary { op, operand, .. } => {
            let symbol = match op {
                UnaryOp::Not => "!",
                UnaryOp::Negate => "-",
            };
            format!("{symbol}{}", nested(operand, 8))
        }
        Expr::Binary {
            op, left, right, ..
        } => format!(
            "{} {} {}",
            nested(left, op.precedence()),
            binary(*op),
            nested(right, op.precedence() + 1)
        ),
        Expr::Conditional {
            condition,
            then,
            otherwise,
            ..
        } => format!(
            "{} ? {} : {}",
            nested(condition, 1),
            nested(then, 1),
            nested(otherwise, 1)
        ),
    }
}

/// The name a binding reads as in a Vue template.
///
/// A prop reaches the template through `props`, and everything else is a name in scope, which is
/// what `<script setup>` exposes.
fn root(binding: Binding, name: &str) -> String {
    match binding {
        Binding::Prop => format!("props.{name}"),
        Binding::State | Binding::Computed if IN_SCRIPT.with(std::cell::Cell::get) => {
            format!("{name}.value")
        }
        _ => name.to_owned(),
    }
}

/// Wrap `expr` in brackets when its own precedence is looser than the position it sits in.
fn nested(expr: &Expr, needed: u8) -> String {
    let text = write_inner(expr);
    if expr.precedence() < needed {
        format!("({text})")
    } else {
        text
    }
}

fn binary(op: BinaryOp) -> &'static str {
    match op {
        BinaryOp::Add => "+",
        BinaryOp::Subtract => "-",
        BinaryOp::Multiply => "*",
        BinaryOp::Divide => "/",
        BinaryOp::Remainder => "%",
        // One equality in the IR, and the strict one is the only sane spelling in TypeScript.
        BinaryOp::Equal => "===",
        BinaryOp::NotEqual => "!==",
        BinaryOp::Less => "<",
        BinaryOp::LessOrEqual => "<=",
        BinaryOp::Greater => ">",
        BinaryOp::GreaterOrEqual => ">=",
        BinaryOp::And => "&&",
        BinaryOp::Or => "||",
        BinaryOp::Coalesce => "??",
    }
}

/// One of the ten calls, in the spelling TypeScript uses for it.
fn call(builtin: Builtin, receiver: &Expr, args: &[Expr]) -> String {
    let on = nested(receiver, 9);
    let arg = |i: usize| args.get(i).map(write).unwrap_or_default();
    match builtin {
        Builtin::Count => format!("{on}.length"),
        // A comparison, not a word: it carries its own brackets so a `!` in front of it negates
        // the whole thing rather than the length alone.
        Builtin::IsEmpty => format!("({on}.length === 0)"),
        Builtin::Trim => format!("{on}.trim()"),
        Builtin::Uppercase => format!("{on}.toUpperCase()"),
        Builtin::Lowercase => format!("{on}.toLowerCase()"),
        Builtin::Round => format!("Math.round({on})"),
        Builtin::Min => format!("Math.min({on}, {})", arg(0)),
        Builtin::Max => format!("Math.max({on}, {})", arg(0)),
        Builtin::Clamp => {
            format!("Math.min(Math.max({on}, {}), {})", arg(0), arg(1))
        }
        Builtin::Text => format!("String({on})"),
        Builtin::Contains => format!("{on}.includes({})", arg(0)),
        // A style at a size is written where the style is, because a CSS variable cannot be
        // taken apart in the page: the template sets the token and the size as two properties.
        Builtin::At => on.clone(),
    }
}

/// Text as a single-quoted literal.
///
/// A template attribute is written in double quotes, so a double-quoted string inside one would
/// have to be escaped into entities, which is unreadable.
pub fn single_quoted(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 2);
    out.push('\'');
    for c in text.chars() {
        match c {
            '\'' => out.push_str("\\'"),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            other => out.push(other),
        }
    }
    out.push('\'');
    out
}

/// An expression inside a template's interpolation, such as `{{ props.post.title }}`.
pub fn interpolated(expr: &Expr) -> String {
    match expr {
        Expr::Text { value, .. } => value.clone(),
        other => format!("{{{{ {} }}}}", write(other)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use diag::Span;

    fn prop(name: &str, path: &[&str]) -> Expr {
        Expr::Ref {
            binding: Binding::Prop,
            name: name.to_owned(),
            path: path.iter().map(|p| (*p).to_owned()).collect(),
            span: Span::ZERO,
        }
    }

    fn state(name: &str) -> Expr {
        Expr::Ref {
            binding: Binding::State,
            name: name.to_owned(),
            path: Vec::new(),
            span: Span::ZERO,
        }
    }

    #[test]
    fn a_prop_reaches_the_template_through_props() {
        assert_eq!(write(&prop("post", &["title"])), "props.post.title");
        assert_eq!(write(&state("expanded")), "expanded");
    }

    #[test]
    fn equality_is_the_strict_one() {
        let expr = Expr::Binary {
            op: BinaryOp::Equal,
            left: Box::new(prop("count", &[])),
            right: Box::new(Expr::Int {
                value: 0,
                span: Span::ZERO,
            }),
            span: Span::ZERO,
        };
        assert_eq!(write(&expr), "props.count === 0");
    }

    #[test]
    fn a_state_read_in_the_script_is_its_value() {
        let state = Expr::Ref {
            binding: Binding::State,
            name: "slid".to_owned(),
            path: vec![],
            span: Span::ZERO,
        };
        assert_eq!(write(&state), "slid");
        assert_eq!(write_script(&state), "slid.value");
    }

    #[test]
    fn writes_every_call_the_way_typescript_spells_it() {
        let items = prop("items", &[]);
        let call_of = |builtin: Builtin, args: Vec<Expr>| {
            write(&Expr::Call {
                builtin,
                receiver: Box::new(items.clone()),
                args,
                span: Span::ZERO,
            })
        };
        assert_eq!(call_of(Builtin::Count, vec![]), "props.items.length");
        assert_eq!(
            call_of(Builtin::IsEmpty, vec![]),
            "(props.items.length === 0)"
        );
        assert_eq!(
            call_of(Builtin::Uppercase, vec![]),
            "props.items.toUpperCase()"
        );
        assert_eq!(
            call_of(
                Builtin::Min,
                vec![Expr::Int {
                    value: 3,
                    span: Span::ZERO
                }]
            ),
            "Math.min(props.items, 3)"
        );
    }

    #[test]
    fn a_string_is_single_quoted_so_an_attribute_needs_no_escaping() {
        assert_eq!(
            write(&Expr::Text {
                value: "open".into(),
                span: Span::ZERO
            }),
            "'open'"
        );
        assert_eq!(single_quoted("it's"), "'it\\'s'");
    }

    #[test]
    fn nothing_is_undefined_which_is_what_vue_reads_as_absent() {
        assert_eq!(write(&Expr::Nothing { span: Span::ZERO }), "undefined");
    }

    #[test]
    fn interpolation_wraps_in_braces() {
        assert_eq!(interpolated(&prop("title", &[])), "{{ props.title }}");
        assert_eq!(
            interpolated(&Expr::Text {
                value: "hi".into(),
                span: Span::ZERO
            }),
            "hi"
        );
    }
}
