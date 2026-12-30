//! Writing an expression the way a person writes it in each of the three languages.

use emit::number;
use ir::{BinaryOp, Binding, Builtin, Expr};

/// Which language an expression is being written for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dialect {
    /// `TypeScript`, as a Vue template reads it: a property is named on its own there, because
    /// the template is given them.
    TypeScript,
    /// `TypeScript`, as `<script setup>` reads it. A property is reached through the object that
    /// declared it there — written bare, as a template writes it, the language has never heard
    /// of the name.
    TypeScriptInScript,
    /// Swift, as the `SwiftUI` reader reads it.
    Swift,
    /// Kotlin, as the Compose reader reads it.
    Kotlin,
}

impl Dialect {
    /// How a token is spelled: `color.ink` in a template, `WeftColor.ink` in native code.
    pub fn token_name(self, written: &str) -> String {
        let Some((group, name)) = written.split_once('.') else {
            return written.to_owned();
        };
        match self {
            Self::TypeScript | Self::TypeScriptInScript => written.to_owned(),
            Self::Swift | Self::Kotlin => {
                format!("Weft{}.{name}", emit::upper_camel(group))
            }
        }
    }

    /// How the absence of a value is spelled.
    /// How a name from a fixed set is written where a value goes: a leading dot in Swift, the
    /// word itself in a template, and the word itself in Kotlin, where the reader puts it back
    /// against whatever enum the attribute belongs to.
    fn keyword(self, name: &str) -> String {
        match self {
            Self::Swift => format!(".{name}"),
            // A template has no type to hang the name off, so the name is the string itself.
            Self::TypeScript | Self::TypeScriptInScript => format!("'{name}'"),
            Self::Kotlin => name.to_owned(),
        }
    }

    /// The room the device takes at an edge, by the name each language reads it with.
    fn inset(self, edge: &str) -> String {
        let name = format!("weftSafe{}{}", edge[..1].to_uppercase(), &edge[1..]);
        match self {
            Self::Swift | Self::Kotlin | Self::TypeScript | Self::TypeScriptInScript => name,
        }
    }

    /// A list written out, in each language's own brackets.
    fn list(self, items: &[String]) -> String {
        let inside = items.join(", ");
        match self {
            Self::Swift | Self::TypeScript | Self::TypeScriptInScript => format!("[{inside}]"),
            Self::Kotlin => format!("listOf({inside})"),
        }
    }

    /// A run of whole numbers, in each language's own spelling.
    fn range(self, start: &str, end: &str) -> String {
        match self {
            Self::Swift => format!("{start} ..< {end}"),
            Self::Kotlin => format!("{start} until {end}"),
            // A template counts a number itself, and the loop carries the position beside it.
            Self::TypeScript | Self::TypeScriptInScript => end.to_owned(),
        }
    }

    const fn nothing(self) -> &'static str {
        match self {
            Self::TypeScript | Self::TypeScriptInScript => "undefined",
            Self::Swift => "nil",
            Self::Kotlin => "null",
        }
    }

    /// How a binary operator is spelled.
    const fn operator(self, op: BinaryOp) -> &'static str {
        match op {
            BinaryOp::Add => "+",
            BinaryOp::Subtract => "-",
            BinaryOp::Multiply => "*",
            BinaryOp::Divide => "/",
            BinaryOp::Remainder => "%",
            // TypeScript has two equalities and only one of them is sane.
            BinaryOp::Equal => match self {
                Self::TypeScript | Self::TypeScriptInScript => "===",
                _ => "==",
            },
            BinaryOp::NotEqual => match self {
                Self::TypeScript | Self::TypeScriptInScript => "!==",
                _ => "!=",
            },
            BinaryOp::Less => "<",
            BinaryOp::LessOrEqual => "<=",
            BinaryOp::Greater => ">",
            BinaryOp::GreaterOrEqual => ">=",
            BinaryOp::And => "&&",
            BinaryOp::Or => "||",
            BinaryOp::Coalesce => match self {
                Self::Kotlin => "?:",
                _ => "??",
            },
        }
    }
}

/// One expression, parenthesised only where precedence needs it.
pub fn write(expr: &Expr, dialect: Dialect) -> String {
    match expr {
        Expr::Text { value, .. } => quoted(value, dialect),
        Expr::Int { value, .. } => value.to_string(),
        // A fractional value keeps its point, in every dialect: it is the only thing that says
        // the author meant a fractional rather than a whole number, and reading it back as a
        // whole one would change what the component says.
        Expr::Number { value, .. } => {
            let text = number(*value);
            if text.contains('.') {
                text
            } else {
                format!("{text}.0")
            }
        }
        Expr::Bool { value, .. } => value.to_string(),
        Expr::Nothing { .. } => dialect.nothing().to_owned(),
        Expr::Keyword { keyword, .. } => dialect.keyword(keyword),
        Expr::Range { start, end, .. } => {
            dialect.range(&write(start, dialect), &write(end, dialect))
        }
        Expr::List { items, .. } => {
            let written: Vec<String> = items.iter().map(|item| write(item, dialect)).collect();
            dialect.list(&written)
        }
        Expr::Inset { edge, .. } => dialect.inset(edge),
        Expr::StillPreferred { .. } => "weftStillPreferred".to_owned(),
        // A sweep starts over and a breath comes back the way it went; the name says which.
        Expr::Turn {
            duration,
            turning,
            after,
            share,
            on,
            ..
        } => turn(
            duration,
            *turning,
            after.as_deref(),
            share.as_deref(),
            on.as_deref(),
            dialect,
        ),
        Expr::Token { token, .. } => dialect.token_name(&token.written()),
        Expr::Ref {
            name,
            path,
            binding,
            ..
        } => {
            // Kotlin reads `when` as one of its own words wherever it stands, the body as much as
            // the signature, so the name is written the way Kotlin says a name.
            let mut text = match dialect {
                Dialect::Kotlin => emit::kotlin_safe(name),
                Dialect::TypeScriptInScript if *binding == Binding::Prop => {
                    format!("props.{name}")
                }
                _ => name.clone(),
            };
            for part in path {
                text.push('.');
                text.push_str(part);
            }
            text
        }
        Expr::Index { list, index, .. } => {
            format!("{}[{}]", write(list, dialect), write(index, dialect))
        }
        Expr::Call {
            builtin,
            receiver,
            args,
            ..
        } => call(*builtin, receiver, args, dialect),
        Expr::Unary { op, operand, .. } => {
            let inner = write(operand, dialect);
            let inner = if needs_brackets(operand) {
                format!("({inner})")
            } else {
                inner
            };
            format!("{}{inner}", op.symbol())
        }
        Expr::Translation { key, holes, .. } => translation(key, holes, dialect),
        Expr::Binary {
            op, left, right, ..
        } => binary(*op, left, right, dialect),
        Expr::Conditional {
            condition,
            then,
            otherwise,
            ..
        } => conditional(condition, then, otherwise, dialect),
    }
}

/// A call, in the spelling each reader reads it back from.
fn call(builtin: Builtin, receiver: &Expr, args: &[Expr], dialect: Dialect) -> String {
    let target = write(receiver, dialect);
    let written: Vec<String> = args.iter().map(|arg| write(arg, dialect)).collect();
    let joined = written.join(", ");
    match dialect {
        // A template reads a call with no arguments as a property: `items.count`.
        Dialect::TypeScript | Dialect::TypeScriptInScript => {
            if builtin.arity() == 0 {
                format!("{target}.{}", builtin.name())
            } else {
                format!("{target}.{}({joined})", builtin.name())
            }
        }
        Dialect::Swift => match builtin {
            Builtin::Count => format!("{target}.count"),
            Builtin::IsEmpty => format!("{target}.isEmpty"),
            Builtin::Trim => format!("{target}.trimmingCharacters()"),
            Builtin::Uppercase => format!("{target}.uppercased()"),
            Builtin::Lowercase => format!("{target}.lowercased()"),
            Builtin::Round => format!("{target}.rounded()"),
            Builtin::Text => format!("String({target})"),
            other => format!("{target}.{}({joined})", other.name()),
        },
        Dialect::Kotlin => match builtin {
            Builtin::Count => format!("{target}.size"),
            Builtin::IsEmpty => format!("{target}.isEmpty()"),
            Builtin::Trim => format!("{target}.trim()"),
            Builtin::Uppercase => format!("{target}.uppercase()"),
            Builtin::Lowercase => format!("{target}.lowercase()"),
            Builtin::Round => format!("round({target})"),
            Builtin::Min => format!("minOf({target}, {joined})"),
            Builtin::Max => format!("maxOf({target}, {joined})"),
            Builtin::Clamp => format!("{target}.coerceIn({joined})"),
            Builtin::Text => format!("{target}.toString()"),
            Builtin::Contains => format!("{target}.contains({joined})"),
            Builtin::At => format!("{target}.at({joined})"),
        },
    }
}

/// A translated phrase, as the `t` call every client already carries.
fn translation(key: &str, holes: &[(String, Expr)], dialect: Dialect) -> String {
    let key = quoted(key, dialect);
    if holes.is_empty() {
        return format!("t({key})");
    }
    let filled: Vec<String> = holes
        .iter()
        .map(|(name, value)| {
            let value = write(value, dialect);
            match dialect {
                Dialect::TypeScript | Dialect::TypeScriptInScript => format!("{name}: {value}"),
                Dialect::Swift => format!("{}: {value}", quoted(name, dialect)),
                Dialect::Kotlin => format!("{} to {value}", quoted(name, dialect)),
            }
        })
        .collect();
    match dialect {
        // Each language spells a map of holes its own way, and each already does so in the app.
        Dialect::TypeScript | Dialect::TypeScriptInScript => {
            format!("t({key}, {{ {} }})", filled.join(", "))
        }
        Dialect::Swift => format!("t({key}, [{}])", filled.join(", ")),
        Dialect::Kotlin => format!("t({key}, mapOf({}))", filled.join(", ")),
    }
}

/// A binary operation, bracketed only where a tighter operator is nested inside a looser one.
fn binary(op: BinaryOp, left: &Expr, right: &Expr, dialect: Dialect) -> String {
    let side = |expr: &Expr, right_hand: bool| -> String {
        let text = write(expr, dialect);
        let tighter = match expr {
            Expr::Binary { op: inner, .. } => {
                inner.precedence() < op.precedence()
                    || (right_hand && inner.precedence() == op.precedence())
            }
            Expr::Conditional { .. } => true,
            _ => false,
        };
        if tighter { format!("({text})") } else { text }
    };
    format!(
        "{} {} {}",
        side(left, false),
        dialect.operator(op),
        side(right, true)
    )
}

/// A choice between two values, which Kotlin writes as an `if` expression.
fn conditional(condition: &Expr, then: &Expr, otherwise: &Expr, dialect: Dialect) -> String {
    let written = |expr: &Expr| {
        // One choice inside another is bracketed, the way the emitter writes it. Without the
        // brackets the three parts read as one flat list, and the second condition became the
        // first one's alternative.
        let text = write(expr, dialect);
        if matches!(expr, Expr::Conditional { .. }) && dialect != Dialect::Kotlin {
            format!("({text})")
        } else {
            text
        }
    };
    let condition = written(condition);
    let then = written(then);
    let otherwise = written(otherwise);
    match dialect {
        Dialect::Kotlin => format!("if ({condition}) {then} else {otherwise}"),
        _ => format!("{condition} ? {then} : {otherwise}"),
    }
}

/// Whether an expression needs brackets before an operator can be put in front of it.
fn needs_brackets(expr: &Expr) -> bool {
    matches!(expr, Expr::Binary { .. } | Expr::Conditional { .. })
}

/// A string literal, in the quotes the language uses.
pub fn quoted(text: &str, dialect: Dialect) -> String {
    let escaped = text.replace('\\', "\\\\");
    match dialect {
        // A Vue attribute is written in double quotes, so the expression inside uses single ones.
        Dialect::TypeScript | Dialect::TypeScriptInScript => {
            format!("'{}'", escaped.replace('\'', "\\'"))
        }
        _ => format!("\"{}\"", escaped.replace('"', "\\\"")),
    }
}

/// A value that moves by itself, as the component that declares it writes it.
///
/// After how long one turn takes comes the one thing that qualifies it: how long it waits, how far
/// into its own turn it starts, or what it runs on. Each language labels that argument the way that
/// language labels one, and TypeScript, which has no labels, gives it the one shape it could be.
fn turn(
    duration: &Expr,
    turning: ir::Turning,
    after: Option<&Expr>,
    share: Option<&Expr>,
    on: Option<&Expr>,
    dialect: Dialect,
) -> String {
    let name = turning.written();
    let span = write(duration, dialect);
    let labelled = |word: &str, value: &Expr| {
        let held = write(value, dialect);
        match dialect {
            Dialect::TypeScript | Dialect::TypeScriptInScript => {
                format!("{name}({span}, {{ {word}: {held} }})")
            }
            Dialect::Swift => format!("{name}({span}, {word}: {held})"),
            Dialect::Kotlin => format!("{name}({span}, {word} = {held})"),
        }
    };
    match (after, share, on) {
        (Some(after), _, _) => format!("{name}({span}, {})", write(after, dialect)),
        (None, Some(share), _) => labelled("share", share),
        (None, None, Some(on)) => labelled("on", on),
        (None, None, None) => format!("{name}({span})"),
    }
}
