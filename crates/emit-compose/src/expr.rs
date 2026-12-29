//! Writing a Weft expression as Kotlin.

pub(crate) use emit::kotlin_safe as safe;
use emit::{TokenNames, number, quoted};
use ir::{BinaryOp, Builtin, Expr, UnaryOp};

/// Whether an expression names a gradient token anywhere inside it.
pub fn names_a_gradient(expr: &Expr) -> bool {
    match expr {
        Expr::Token { token, .. } => token.kind == ir::TokenKind::Gradient,
        Expr::Conditional {
            condition,
            then,
            otherwise,
            ..
        } => names_a_gradient(condition) || names_a_gradient(then) || names_a_gradient(otherwise),
        Expr::Binary { left, right, .. } => names_a_gradient(left) || names_a_gradient(right),
        Expr::Unary { operand, .. } => names_a_gradient(operand),
        _ => false,
    }
}

/// Whether an expression names a colour token anywhere inside it.
pub fn names_a_colour(expr: &Expr) -> bool {
    match expr {
        Expr::Token { token, .. } => token.kind == ir::TokenKind::Color,
        Expr::Conditional {
            condition,
            then,
            otherwise,
            ..
        } => names_a_colour(condition) || names_a_colour(then) || names_a_colour(otherwise),
        Expr::Binary { left, right, .. } => names_a_colour(left) || names_a_colour(right),
        Expr::Unary { operand, .. } => names_a_colour(operand),
        _ => false,
    }
}

/// Whether a fill asks for a gradient on one branch and a colour on another, which is the only
/// case either type has to give way. A fill choosing between gradients, or between colours, has one
/// type already and needs nothing done to it.
pub fn mixes_a_fill(expr: &Expr) -> bool {
    names_a_gradient(expr) && names_a_colour(expr)
}

/// The same expression with every colour token read as a brush, for the one place Kotlin needs it:
/// a fill that is a gradient on one branch and a colour on another. Compose has a `background` for
/// a colour and a `background` for a brush and will not unify the two, so the colour becomes the
/// brush it already is — one of a single stop.
pub fn as_brush(expr: &Expr) -> String {
    match expr {
        Expr::Token { token, .. } if token.kind == ir::TokenKind::Color => {
            format!("SolidColor({})", write(expr))
        }
        Expr::Conditional {
            condition,
            then,
            otherwise,
            ..
        } => format!(
            "if ({}) {} else {}",
            write(condition),
            as_brush(then),
            as_brush(otherwise)
        ),
        _ => write(expr),
    }
}

/// One expression as Kotlin, parenthesised only where precedence needs it.
pub fn write(expr: &Expr) -> String {
    match expr {
        Expr::Text { value, .. } => quoted(value),
        Expr::Int { value, .. } => value.to_string(),
        // Kotlin infers `Double` from a decimal literal, and a whole one needs the point.
        Expr::Number { value, .. } => {
            let text = number(*value);
            if text.contains('.') {
                text
            } else {
                format!("{text}.0")
            }
        }
        Expr::Bool { value, .. } => value.to_string(),
        Expr::Nothing { .. } => "null".to_owned(),
        // A name from a fixed set. Which enum it belongs to is the attribute's, so the word is
        // written as it stands and the call site puts it against its own type.
        Expr::Keyword { keyword, .. } => keyword.clone(),
        Expr::Range { start, end, .. } => format!("{} until {}", write(start), write(end)),
        Expr::List { items, .. } => format!(
            "listOf({})",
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
                    .map(|(name, value)| format!("{} to {}", quoted(name), write(value)))
                    .collect();
                format!("t({key}, mapOf({}))", filled.join(", "))
            }
        }
        Expr::Token { token, .. } => TokenNames::qualified(token),
        Expr::Ref { name, path, .. } => {
            let mut out = safe(name);
            for part in path {
                out.push('.');
                out.push_str(part);
            }
            out
        }
        Expr::Index { list, index, .. } => format!("{}[{}]", nested(list, 9), write(index)),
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
        } => {
            format!(
                "{} {} {}",
                nested(left, op.precedence()),
                binary(*op),
                nested(right, op.precedence() + 1)
            )
        }
        // Kotlin has no conditional operator, and `if` is an expression there.
        Expr::Conditional {
            condition,
            then,
            otherwise,
            ..
        } => {
            format!(
                "if ({}) {} else {}",
                write(condition),
                nested(then, 1),
                nested(otherwise, 1)
            )
        }
    }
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
        BinaryOp::Coalesce => "?:",
    }
}

/// One of the ten calls, in the spelling Kotlin uses for it.
/// An expression that works out a length, where a bare fraction has to say it is a `Float`.
///
/// Compose multiplies a `Dp` by a `Float` or a whole number and by nothing else, so a size worked
/// out as a share of another — two fifths of a disc, say — cannot be written with the `Double` a
/// decimal literal means on its own. Everything but the fractions is written as it always is.
pub fn length(expr: &Expr) -> String {
    match expr {
        Expr::Number { value, .. } => format!("{}f", number(*value)),
        Expr::Binary {
            op, left, right, ..
        } if matches!(op, ir::BinaryOp::Multiply | ir::BinaryOp::Divide) => {
            format!("{} {} {}", length(left), binary(*op), length(right))
        }
        other => write(other),
    }
}

fn call(builtin: Builtin, receiver: &Expr, args: &[Expr]) -> String {
    let on = nested(receiver, 9);
    let arg = |i: usize| args.get(i).map(write).unwrap_or_default();
    match builtin {
        // `.count()` reads a string and a collection alike, where `.size` is a collection's
        // alone: a component counting the characters of a word would not compile.
        Builtin::Count => format!("{on}.count()"),
        Builtin::IsEmpty => format!("{on}.isEmpty()"),
        Builtin::Trim => format!("{on}.trim()"),
        Builtin::Uppercase => format!("{on}.uppercase()"),
        Builtin::Lowercase => format!("{on}.lowercase()"),
        Builtin::Round => format!("kotlin.math.round({on})"),
        Builtin::Min => format!("minOf({on}, {})", arg(0)),
        Builtin::Max => format!("maxOf({on}, {})", arg(0)),
        Builtin::Clamp => format!("{on}.coerceIn({}, {})", arg(0), arg(1)),
        Builtin::Text => format!("{on}.toString()"),
        Builtin::Contains => format!("{on}.contains({})", arg(0)),
        // A text style at a size the component works out: the scale keeps everything else.
        Builtin::At => format!("{on}.at({})", args.first().map(length).unwrap_or_default()),
    }
}

/// An expression inside a Kotlin string template, such as `${post.title}`.
pub fn interpolated(expr: &Expr) -> String {
    match expr {
        Expr::Text { value, .. } => value.clone(),
        Expr::Ref { name, path, .. } if path.is_empty() => format!("${}", safe(name)),
        other => format!("${{{}}}", write(other)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use diag::Span;
    use ir::{Binding, TokenKind, TokenRef};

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

    #[test]
    fn writes_literals_the_way_kotlin_types_them() {
        assert_eq!(write(&int(3)), "3");
        assert_eq!(
            write(&Expr::Number {
                value: 2.0,
                span: Span::ZERO
            }),
            "2.0"
        );
        assert_eq!(
            write(&Expr::Number {
                value: 0.5,
                span: Span::ZERO
            }),
            "0.5"
        );
        assert_eq!(write(&Expr::Nothing { span: Span::ZERO }), "null");
    }

    #[test]
    fn a_conditional_is_an_if_expression() {
        let expr = Expr::Conditional {
            condition: Box::new(prop("expanded", &[])),
            then: Box::new(int(1)),
            otherwise: Box::new(int(3)),
            span: Span::ZERO,
        };
        assert_eq!(write(&expr), "if (expanded) 1 else 3");
    }

    #[test]
    fn coalesce_is_the_elvis_operator() {
        let expr = Expr::Binary {
            op: BinaryOp::Coalesce,
            left: Box::new(prop("name", &[])),
            right: Box::new(Expr::Text {
                value: "Anonymous".into(),
                span: Span::ZERO,
            }),
            span: Span::ZERO,
        };
        assert_eq!(write(&expr), "name ?: \"Anonymous\"");
    }

    #[test]
    fn writes_every_call_the_way_kotlin_spells_it() {
        let items = prop("items", &[]);
        let call_of = |builtin: Builtin, args: Vec<Expr>| {
            write(&Expr::Call {
                builtin,
                receiver: Box::new(items.clone()),
                args,
                span: Span::ZERO,
            })
        };
        assert_eq!(call_of(Builtin::Count, vec![]), "items.count()");
        assert_eq!(call_of(Builtin::IsEmpty, vec![]), "items.isEmpty()");
        assert_eq!(call_of(Builtin::Uppercase, vec![]), "items.uppercase()");
        assert_eq!(call_of(Builtin::Min, vec![int(3)]), "minOf(items, 3)");
        assert_eq!(
            call_of(Builtin::Clamp, vec![int(0), int(9)]),
            "items.coerceIn(0, 9)"
        );
        assert_eq!(call_of(Builtin::Text, vec![]), "items.toString()");
    }

    #[test]
    fn a_token_is_its_qualified_name() {
        let token = Expr::Token {
            token: TokenRef::new(TokenKind::Dimension, "md"),
            span: Span::ZERO,
        };
        assert_eq!(write(&token), "WeftSpace.md");
    }

    #[test]
    fn interpolation_uses_a_brace_only_where_it_must() {
        assert_eq!(interpolated(&prop("title", &[])), "$title");
        assert_eq!(interpolated(&prop("post", &["title"])), "${post.title}");
        assert_eq!(
            interpolated(&Expr::Text {
                value: "hi".into(),
                span: Span::ZERO
            }),
            "hi"
        );
    }

    /// Compose takes a fill as a colour or as a brush and never as both, so a fill that is a
    /// gradient on one branch and a colour on another reads the colour as the brush it already is.
    #[test]
    fn a_fill_that_mixes_a_gradient_and_a_colour_reads_as_a_brush() {
        let fill = Expr::Conditional {
            condition: Box::new(prop("overMedia", &[])),
            then: Box::new(Expr::Token {
                token: TokenRef::new(TokenKind::Color, "onMedia"),
                span: Span::ZERO,
            }),
            otherwise: Box::new(Expr::Token {
                token: TokenRef::new(TokenKind::Gradient, "pool"),
                span: Span::ZERO,
            }),
            span: Span::ZERO,
        };
        assert!(names_a_gradient(&fill));
        assert!(mixes_a_fill(&fill));
        assert_eq!(
            as_brush(&fill),
            "if (overMedia) SolidColor(WeftColor.onMedia) else WeftGradient.pool"
        );
    }

    /// Two gradients need nothing either, and asking only whether a gradient is named got this
    /// wrong: it wrapped a choice between three gradients and imported a name nothing used.
    #[test]
    fn a_fill_of_two_gradients_stays_a_gradient() {
        let fill = Expr::Conditional {
            condition: Box::new(prop("asked", &[])),
            then: Box::new(Expr::Token {
                token: TokenRef::new(TokenKind::Gradient, "request"),
                span: Span::ZERO,
            }),
            otherwise: Box::new(Expr::Token {
                token: TokenRef::new(TokenKind::Gradient, "sent"),
                span: Span::ZERO,
            }),
            span: Span::ZERO,
        };
        assert!(names_a_gradient(&fill));
        assert!(
            !mixes_a_fill(&fill),
            "one type on both branches needs no brush"
        );
    }

    /// Two colours need no brush between them: the type is already common to both branches.
    #[test]
    fn a_fill_of_two_colours_stays_a_colour() {
        let fill = Expr::Conditional {
            condition: Box::new(prop("overMedia", &[])),
            then: Box::new(Expr::Token {
                token: TokenRef::new(TokenKind::Color, "onMediaDim"),
                span: Span::ZERO,
            }),
            otherwise: Box::new(Expr::Token {
                token: TokenRef::new(TokenKind::Color, "surface2"),
                span: Span::ZERO,
            }),
            span: Span::ZERO,
        };
        assert!(!names_a_gradient(&fill));
    }

    #[test]
    fn brackets_only_where_precedence_needs_it() {
        let sum = Expr::Binary {
            op: BinaryOp::Add,
            left: Box::new(int(1)),
            right: Box::new(int(2)),
            span: Span::ZERO,
        };
        let product = Expr::Binary {
            op: BinaryOp::Multiply,
            left: Box::new(sum),
            right: Box::new(int(3)),
            span: Span::ZERO,
        };
        assert_eq!(write(&product), "(1 + 2) * 3");
    }
}
