//! Writing a Weft expression as Swift.

use emit::{TokenNames, number, quoted};
use ir::{BinaryOp, Binding, Builtin, Expr};

/// One expression as Swift, parenthesised only where precedence needs it.
pub fn write(expr: &Expr) -> String {
    match expr {
        Expr::Text { value, .. } => quoted(value),
        Expr::Int { value, .. } => value.to_string(),
        Expr::Number { value, .. } => number(*value),
        Expr::Bool { value, .. } => value.to_string(),
        Expr::Nothing { .. } => "nil".to_owned(),
        // A name from a fixed set, which SwiftUI writes against whatever type the position
        // expects: `.semibold` in a weight, `.bottom` in an alignment.
        Expr::Keyword { keyword, .. } => format!(".{}", emit::camel_from_kebab(keyword)),
        Expr::Range { start, end, .. } => format!("{} ..< {}", write(start), write(end)),
        Expr::List { items, .. } => format!(
            "[{}]",
            items.iter().map(write).collect::<Vec<_>>().join(", ")
        ),
        Expr::Inset { edge, .. } => format!("weftSafe{}", emit::upper_camel(edge)),
        // The value itself is declared beside the component, so where it is read it is a name.
        Expr::StillPreferred { .. } => "weftStillPreferred".to_owned(),
        // A loop is what a piece of state starts as, and the state is written with the
        // platform's own repeating animation; where it is read, it is read by its own name. This
        // is the value before the first turn, which is where a loop begins.
        Expr::Turn { .. } => "0".to_owned(),
        Expr::Translation { key, holes, .. } => {
            let key = quoted(key);
            if holes.is_empty() {
                format!("t({key})")
            } else {
                let filled: Vec<String> = holes
                    .iter()
                    .map(|(name, value)| format!("{}: {}", quoted(name), write(value)))
                    .collect();
                format!("t({key}, [{}])", filled.join(", "))
            }
        }
        Expr::Token { token, .. } => TokenNames::qualified(token),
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
        Expr::Index { list, index, .. } => {
            format!("{}[{}]", nested(list, 9), write(index))
        }
        Expr::Call {
            builtin,
            receiver,
            args,
            ..
        } => call(*builtin, receiver, args),
        Expr::Unary { op, operand, .. } => {
            format!("{}{}", op.symbol(), nested(operand, 8))
        }
        Expr::Binary {
            op, left, right, ..
        } => {
            let symbol = binary(*op);
            format!(
                "{} {symbol} {}",
                nested(left, op.precedence()),
                nested(right, op.precedence() + 1)
            )
        }
        Expr::Conditional {
            condition,
            then,
            otherwise,
            ..
        } => {
            format!(
                "{} ? {} : {}",
                nested(condition, 1),
                nested(then, 1),
                nested(otherwise, 1)
            )
        }
    }
}

/// The name a binding reads as in Swift.
///
/// A prop, a piece of state and a loop item are all plain names in a `View`; only an event is
/// renamed, because Swift names a closure for what it does rather than for when it happens.
fn root(binding: Binding, name: &str) -> String {
    // Every binding is a plain name inside a `View`; the check pass is what guarantees the name
    // is one the component declares.
    let _ = binding;
    name.to_owned()
}

/// Wrap `expr` in brackets when its own precedence is looser than the position it sits in.
fn nested(expr: &Expr, needed: u8) -> String {
    let text = write(expr);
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
        BinaryOp::Equal => "==",
        BinaryOp::NotEqual => "!=",
        BinaryOp::Less => "<",
        BinaryOp::LessOrEqual => "<=",
        BinaryOp::Greater => ">",
        BinaryOp::GreaterOrEqual => ">=",
        BinaryOp::And => "&&",
        BinaryOp::Or => "||",
        BinaryOp::Coalesce => "??",
    }
}

/// One of the ten calls, in the spelling Swift uses for it.
fn call(builtin: Builtin, receiver: &Expr, args: &[Expr]) -> String {
    let on = nested(receiver, 9);
    let arg = |i: usize| args.get(i).map(write).unwrap_or_default();
    match builtin {
        Builtin::Count => format!("{on}.count"),
        Builtin::IsEmpty => format!("{on}.isEmpty"),
        Builtin::Trim => format!("{on}.trimmingCharacters(in: .whitespacesAndNewlines)"),
        Builtin::Uppercase => format!("{on}.uppercased()"),
        Builtin::Lowercase => format!("{on}.lowercased()"),
        Builtin::Round => format!("{on}.rounded()"),
        // `Swift.min` rather than `min`, so a property called `min` on a model never shadows it.
        Builtin::Min => format!("Swift.min({on}, {})", arg(0)),
        Builtin::Max => format!("Swift.max({on}, {})", arg(0)),
        Builtin::Clamp => {
            format!("Swift.min(Swift.max({on}, {}), {})", arg(0), arg(1))
        }
        Builtin::Text => format!("String({on})"),
        Builtin::Contains => format!("{on}.contains({})", arg(0)),
    }
}

/// An expression as a `Text` interpolation segment, such as `\(post.title)`.
pub fn interpolated(expr: &Expr) -> String {
    match expr {
        Expr::Text { value, .. } => value.clone(),
        other => format!("\\({})", write(other)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use diag::Span;
    use ir::{TokenKind, TokenRef};

    fn prop(name: &str, path: &[&str]) -> Expr {
        Expr::Ref {
            binding: Binding::Prop,
            name: name.to_owned(),
            path: path.iter().map(|p| (*p).to_owned()).collect(),
            span: Span::ZERO,
        }
    }

    fn int(value: i64) -> Expr {
        Expr::Int {
            value,
            span: Span::ZERO,
        }
    }

    fn binary_expr(op: BinaryOp, left: Expr, right: Expr) -> Expr {
        Expr::Binary {
            op,
            left: Box::new(left),
            right: Box::new(right),
            span: Span::ZERO,
        }
    }

    #[test]
    fn writes_literals_and_names() {
        assert_eq!(write(&int(3)), "3");
        assert_eq!(
            write(&Expr::Number {
                value: 0.5,
                span: Span::ZERO
            }),
            "0.5"
        );
        assert_eq!(
            write(&Expr::Text {
                value: "hi".into(),
                span: Span::ZERO
            }),
            "\"hi\""
        );
        assert_eq!(write(&Expr::Nothing { span: Span::ZERO }), "nil");
        assert_eq!(
            write(&prop("post", &["author", "name"])),
            "post.author.name"
        );
    }

    #[test]
    fn writes_a_token_as_its_qualified_name() {
        let token = Expr::Token {
            token: TokenRef::new(TokenKind::Dimension, "md"),
            span: Span::ZERO,
        };
        assert_eq!(write(&token), "WeftSpace.md");
    }

    #[test]
    fn brackets_only_where_precedence_needs_it() {
        let sum = binary_expr(BinaryOp::Add, int(1), int(2));
        let product = binary_expr(BinaryOp::Multiply, sum.clone(), int(3));
        assert_eq!(write(&product), "(1 + 2) * 3");
        let other = binary_expr(
            BinaryOp::Add,
            int(3),
            binary_expr(BinaryOp::Multiply, int(1), int(2)),
        );
        assert_eq!(write(&other), "3 + 1 * 2");
    }

    #[test]
    fn subtraction_keeps_its_right_hand_side_together() {
        let inner = binary_expr(BinaryOp::Subtract, int(2), int(1));
        let outer = binary_expr(BinaryOp::Subtract, int(5), inner);
        assert_eq!(write(&outer), "5 - (2 - 1)");
    }

    #[test]
    fn writes_every_call_the_way_swift_spells_it() {
        let items = prop("items", &[]);
        let call_of = |builtin: Builtin, args: Vec<Expr>| {
            write(&Expr::Call {
                builtin,
                receiver: Box::new(items.clone()),
                args,
                span: Span::ZERO,
            })
        };
        assert_eq!(call_of(Builtin::Count, vec![]), "items.count");
        assert_eq!(call_of(Builtin::IsEmpty, vec![]), "items.isEmpty");
        assert_eq!(call_of(Builtin::Uppercase, vec![]), "items.uppercased()");
        assert_eq!(
            call_of(Builtin::Trim, vec![]),
            "items.trimmingCharacters(in: .whitespacesAndNewlines)"
        );
        assert_eq!(call_of(Builtin::Min, vec![int(3)]), "Swift.min(items, 3)");
        assert_eq!(
            call_of(Builtin::Clamp, vec![int(0), int(9)]),
            "Swift.min(Swift.max(items, 0), 9)"
        );
        assert_eq!(call_of(Builtin::Text, vec![]), "String(items)");
    }

    #[test]
    fn writes_a_conditional_and_coalesce() {
        let expr = Expr::Conditional {
            condition: Box::new(prop("expanded", &[])),
            then: Box::new(Expr::Nothing { span: Span::ZERO }),
            otherwise: Box::new(int(3)),
            span: Span::ZERO,
        };
        assert_eq!(write(&expr), "expanded ? nil : 3");
        let coalesce = binary_expr(
            BinaryOp::Coalesce,
            prop("name", &[]),
            Expr::Text {
                value: "Anonymous".into(),
                span: Span::ZERO,
            },
        );
        assert_eq!(write(&coalesce), "name ?? \"Anonymous\"");
    }

    #[test]
    fn interpolates_text_without_escaping_a_literal() {
        assert_eq!(
            interpolated(&Expr::Text {
                value: "hi".into(),
                span: Span::ZERO
            }),
            "hi"
        );
        assert_eq!(interpolated(&prop("post", &["title"])), "\\(post.title)");
    }
}
