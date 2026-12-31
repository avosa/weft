//! Reading a Kotlin expression into the Weft expression grammar.

use diag::{Diagnostic, Span};
use ir::{BinaryOp, Binding, Builtin, Expr, TokenKind, TokenRef, UnaryOp};
use read_tree::{Node, Scope};

/// Lower one expression, reporting anything outside the subset.
pub fn read(node: Node<'_>, scope: &Scope, path: &std::path::Path) -> Result<Expr, Diagnostic> {
    let span = node.span();
    match node.kind() {
        "string_literal" => Ok(Expr::Text {
            value: string_text(node),
            span,
        }),
        // The grammar has one literal for every number, so the text decides which it is.
        "number_literal" | "integer_literal" | "real_literal" | "float_literal"
        | "long_literal" | "hex_literal" => {
            let text = node.text().trim_end_matches(['f', 'F', 'L']);
            if let Ok(value) = text.parse::<i64>() {
                Ok(Expr::Int { value, span })
            } else {
                text.parse()
                    .map(|value| Expr::Number { value, span })
                    .map_err(|_| outside(node, path, "a number Weft can write"))
            }
        }
        "boolean_literal" => Ok(Expr::Bool {
            value: node.text() == "true",
            span,
        }),
        "null_literal" | "null" => Ok(Expr::Nothing { span }),
        // The grammar reads `true`, `false` and `null` as plain identifiers in some positions.
        "identifier" | "simple_identifier" if inset(node.text(), span).is_some() => {
            Ok(inset(node.text(), span).expect("just checked"))
        }
        "identifier" | "simple_identifier" => Ok(match node.name() {
            "true" => Expr::Bool { value: true, span },
            "false" => Expr::Bool { value: false, span },
            "null" => Expr::Nothing { span },
            name => reference(name, Vec::new(), scope, span),
        }),
        // A length not specified is Compose's word for a length that is nothing: a cap a panel
        // does without. It is read as nothing so the three languages say one thing.
        "navigation_expression"
            if node.text().split_whitespace().collect::<String>() == "Dp.Unspecified" =>
        {
            Ok(Expr::Nothing { span })
        }
        "navigation_expression" => navigation(node, scope, path),
        "call_expression" => call(node, scope, path),
        "unary_expression" | "prefix_expression" => prefix(node, scope, path),
        // One node covers every binary operator, and the text says which one it is. An infix call
        // is one too: `0 until n` is written as a function between its operands.
        "binary_expression" | "infix_expression" | "range_expression" => binary(node, scope, path),
        "if_expression" => conditional(node, scope, path),
        "value_argument" => node
            .children()
            .into_iter()
            .next_back()
            .ok_or_else(|| outside(node, path, "an argument with a value"))
            .and_then(|inner| read(inner, scope, path)),
        // `faces[at]` is one item out of a list. Nothing read it, so a pile of faces drawn from a
        // loop's own index could not be read back from the Kotlin its emitter wrote.
        "index_expression" | "indexing_expression" => {
            let children = node.children();
            let (Some(list), Some(index)) = (children.first().copied(), children.last().copied())
            else {
                return Err(outside(node, path, "a list and an index"));
            };
            Ok(Expr::Index {
                list: Box::new(read(list, scope, path)?),
                index: Box::new(read(index, scope, path)?),
                span,
            })
        }
        "parenthesized_expression" => node
            .children()
            .first()
            .copied()
            .ok_or_else(|| outside(node, path, "an expression inside the brackets"))
            .and_then(|inner| read(inner, scope, path)),
        _ => Err(outside(
            node,
            path,
            "the subset is literals, names, properties, the ten calls, arithmetic, comparison, \
             logic and `if` as an expression",
        )),
    }
}

/// A name, with the binding the scope gives it.
fn reference(name: &str, path: Vec<String>, scope: &Scope, span: Span) -> Expr {
    Expr::Ref {
        binding: scope.binding(name).unwrap_or(Binding::Unresolved),
        name: name.to_owned(),
        path,
        span,
    }
}

/// A property read, which may instead be a token such as `WeftSpace.md`.
fn navigation(node: Node<'_>, scope: &Scope, path: &std::path::Path) -> Result<Expr, Diagnostic> {
    // `16.dp` and `0.4.sp` are a number in the units Compose states them in, which Weft holds as
    // the number itself: every platform writes its own units back out.
    let written = node.text();
    let text = written.trim();
    if let Some(number) = text
        .strip_suffix(".dp")
        .or_else(|| text.strip_suffix(".sp"))
        && let Ok(value) = number.parse::<f64>()
    {
        let span = node.span();
        return Ok(if value.fract() == 0.0 {
            #[expect(
                clippy::cast_possible_truncation,
                reason = "guarded: the value is whole"
            )]
            Expr::Int {
                value: value as i64,
                span,
            }
        } else {
            Expr::Number { value, span }
        });
    }
    // A length whose number is worked out rather than written — `-(8 * at).dp` — is the units
    // around the value, not a property of it. The units are Compose's own, so what is read back
    // is the value the receiver holds.
    if matches!(
        node.children().last().map(|last| last.text().trim()),
        Some("dp" | ".dp" | "sp" | ".sp")
    ) && let Some(receiver) = node.children().first().copied()
        && (!matches!(receiver.kind(), "identifier" | "simple_identifier")
            || scope.has(receiver.text()))
    {
        // A name in scope under units is that name: a bare-number prop the emitter measured.
        return read(receiver, scope, path);
    }
    let mut parts: Vec<String> = Vec::new();
    let mut current = node;
    loop {
        let children = current.children();
        let (Some(first), Some(last)) = (children.first().copied(), children.last().copied())
        else {
            break;
        };
        parts.push(last.text().to_owned());
        if first.kind() == "navigation_expression" {
            current = first;
            continue;
        }
        parts.reverse();
        let root = first.text();
        if !scope.has(root)
            && let Some(kind) = token_group(root)
        {
            return Ok(Expr::Token {
                token: TokenRef::new(kind, parts.join(".")),
                span: node.span(),
            });
        }
        return Ok(property(root, parts, scope, node.span()));
    }
    Err(outside(node, path, "a property read from a name"))
}

/// The token group a generated object name stands for.
pub(crate) fn token_group(name: &str) -> Option<TokenKind> {
    let suffix = name.strip_prefix("Weft")?;
    TokenKind::ALL
        .into_iter()
        .find(|kind| suffix.eq_ignore_ascii_case(kind.prefix()))
}

/// A property read, or one of the calls written as a property.
///
/// `items.size` is the count call, not a property called `size`. Every reader applies the same
/// rule, which is what lets the same component in three languages produce the same IR.
fn property(root: &str, mut parts: Vec<String>, scope: &Scope, span: Span) -> Expr {
    if let Some(last) = parts.last()
        && let Some(builtin) = builtin_of(last).filter(|builtin| builtin.arity() == 0)
    {
        parts.pop();
        return Expr::Call {
            builtin,
            receiver: Box::new(reference(root, parts, scope, span)),
            args: Vec::new(),
            span,
        };
    }
    reference(root, parts, scope, span)
}

/// One of the ten calls.
fn call(node: Node<'_>, scope: &Scope, path: &std::path::Path) -> Result<Expr, Diagnostic> {
    // `t("key")` is a translated phrase, which the app already carries a `t` for.
    let callee = node
        .children()
        .into_iter()
        .next()
        .map(|child| child.text().trim().to_owned())
        .unwrap_or_default();
    if callee == "t" {
        return translation(node, scope, path);
    }

    let children = node.children();
    let Some(target) = children.first().copied() else {
        return Err(outside(node, path, "a call Weft knows"));
    };
    let arguments: Vec<Node<'_>> = node
        .child_of("value_arguments")
        .map(|values| values.children_of("value_argument"))
        .unwrap_or_default();

    // `x.uppercase()` reaches here as a navigation plus arguments.
    if target.kind() == "navigation_expression" {
        let inner = target.children();
        let (Some(receiver), Some(name)) = (inner.first().copied(), inner.last().copied()) else {
            return Err(outside(node, path, "something to call it on"));
        };
        if let Some(builtin) = builtin_of(name.text()) {
            let mut args = Vec::new();
            for argument in &arguments {
                args.push(read(*argument, scope, path)?);
            }
            let on = read(receiver, scope, path)?;
            // Kotlin reads `!mark.isEmpty()` as the call negated, and the grammar hangs the call
            // off the negation instead. Taking the tree at its word made a row draw whenever its
            // word was empty rather than whenever it was not.
            if let Expr::Unary {
                op: UnaryOp::Not,
                operand,
                ..
            } = on
            {
                return Ok(Expr::Unary {
                    op: UnaryOp::Not,
                    operand: Box::new(Expr::Call {
                        builtin,
                        receiver: operand,
                        args,
                        span: node.span(),
                    }),
                    span: node.span(),
                });
            }
            return Ok(Expr::Call {
                builtin,
                receiver: Box::new(on),
                args,
                span: node.span(),
            });
        }
    }

    // `minOf(x, 3)`, `maxOf(x, 3)` and `kotlin.math.round(x)` take the value as an argument.
    let name = target.text();
    let free = if name.ends_with("round") {
        Some(Builtin::Round)
    } else {
        match name {
            "minOf" => Some(Builtin::Min),
            "maxOf" => Some(Builtin::Max),
            _ => None,
        }
    };
    if let Some(builtin) = free {
        let mut read_arguments = Vec::new();
        for argument in &arguments {
            read_arguments.push(read(*argument, scope, path)?);
        }
        let mut iter = read_arguments.into_iter();
        let receiver = iter
            .next()
            .ok_or_else(|| outside(node, path, "a value to work on"))?;
        return Ok(Expr::Call {
            builtin,
            receiver: Box::new(receiver),
            args: iter.collect(),
            span: node.span(),
        });
    }

    Err(outside(
        node,
        path,
        "move the work to a view model and pass the result in as a parameter",
    ))
}

/// The call a Kotlin spelling stands for.
fn builtin_of(name: &str) -> Option<Builtin> {
    Some(match name {
        // Kotlin spells a count two ways and Weft writes the one that reads both a string and a
        // collection. Both are read back, because a component written by hand says either.
        "size" | "length" | "count" => Builtin::Count,
        "isEmpty" => Builtin::IsEmpty,
        "trim" => Builtin::Trim,
        "uppercase" => Builtin::Uppercase,
        "lowercase" => Builtin::Lowercase,
        "coerceIn" => Builtin::Clamp,
        "toString" => Builtin::Text,
        other => Builtin::from_name(other)?,
    })
}

/// A unary operation.
fn prefix(node: Node<'_>, scope: &Scope, path: &std::path::Path) -> Result<Expr, Diagnostic> {
    let text = node.text();
    let op = if text.starts_with('!') {
        UnaryOp::Not
    } else if text.starts_with('-') {
        UnaryOp::Negate
    } else {
        return Err(outside(node, path, "the unary operators are `!` and `-`"));
    };
    let operand = node
        .children()
        .into_iter()
        .next_back()
        .ok_or_else(|| outside(node, path, "something to apply it to"))?;
    let operand = read(operand, scope, path)?;
    if op == UnaryOp::Negate {
        return Ok(Expr::negated(operand, node.span()));
    }
    Ok(Expr::Unary {
        op,
        operand: Box::new(operand),
        span: node.span(),
    })
}

/// A binary operation, whose operator the grammar leaves in the text.
fn binary(node: Node<'_>, scope: &Scope, path: &std::path::Path) -> Result<Expr, Diagnostic> {
    let children = node.children();
    let (Some(left), Some(right)) = (children.first(), children.last()) else {
        return Err(outside(node, path, "two operands"));
    };
    let whole = node.text();
    let between = &whole[left.text().len()..whole.len() - right.text().len()];
    // `0 until n` is a run of whole numbers rather than an operation on two of them.
    if between.trim() == "until" {
        return Ok(Expr::Range {
            start: Box::new(read(*left, scope, path)?),
            end: Box::new(read(*right, scope, path)?),
            span: node.span(),
        });
    }
    let op = operator(between.trim())
        .ok_or_else(|| outside(node, path, "an operator Weft can write on every platform"))?;
    Ok(Expr::compared(
        op,
        read(*left, scope, path)?,
        read(*right, scope, path)?,
        node.span(),
    ))
}

/// The operator a symbol stands for.
fn operator(symbol: &str) -> Option<BinaryOp> {
    Some(match symbol {
        "+" => BinaryOp::Add,
        "-" => BinaryOp::Subtract,
        "*" => BinaryOp::Multiply,
        "/" => BinaryOp::Divide,
        "%" => BinaryOp::Remainder,
        "==" => BinaryOp::Equal,
        "!=" => BinaryOp::NotEqual,
        "<" => BinaryOp::Less,
        "<=" => BinaryOp::LessOrEqual,
        ">" => BinaryOp::Greater,
        ">=" => BinaryOp::GreaterOrEqual,
        "&&" => BinaryOp::And,
        "||" => BinaryOp::Or,
        "?:" => BinaryOp::Coalesce,
        _ => return None,
    })
}

/// `if` as an expression, which is how Kotlin writes a choice between two values.
fn conditional(node: Node<'_>, scope: &Scope, path: &std::path::Path) -> Result<Expr, Diagnostic> {
    let children = node.children();
    if children.len() < 3 {
        return Err(outside(
            node,
            path,
            "a condition, a value and another value",
        ));
    }
    Ok(Expr::Conditional {
        condition: Box::new(read(children[0], scope, path)?),
        then: Box::new(read(children[1], scope, path)?),
        otherwise: Box::new(read(children[2], scope, path)?),
        span: node.span(),
    })
}

/// The text a string literal holds, with its quotes and interpolation removed.
pub fn string_text(node: Node<'_>) -> String {
    let text = node.text();
    text.trim_matches('"').to_owned()
}

/// `t("key")`, and `t("key", mapOf("name" to value))` where the phrase names holes.
fn translation(node: Node<'_>, scope: &Scope, path: &std::path::Path) -> Result<Expr, Diagnostic> {
    let arguments = node
        .child_of("value_arguments")
        .map(|values| values.children_of("value_argument"))
        .unwrap_or_default();
    let key = arguments
        .first()
        .and_then(|argument| argument.find("string_literal"))
        .map(string_text)
        .ok_or_else(|| outside(node, path, "a translation takes the key as a plain string"))?;

    // `mapOf("name" to value)` holds each pair as an infix expression inside one argument.
    let mut holes = Vec::new();
    if let Some(map) = arguments.get(1) {
        for pair in map.find_all("infix_expression") {
            let parts: Vec<Node<'_>> = pair
                .children()
                .into_iter()
                .filter(|child| child.text().trim() != "to")
                .collect();
            let [name, value] = parts.as_slice() else {
                continue;
            };
            holes.push((string_text(*name), read(*value, scope, path)?));
        }
    }
    Ok(Expr::Translation {
        key,
        holes,
        span: node.span(),
    })
}

/// Whether a string literal holds an interpolation, and what it interpolates.
pub fn interpolation(node: Node<'_>) -> Option<Node<'_>> {
    node.find("interpolated_expression")
        .and_then(|inner| inner.children().first().copied())
        .or_else(|| node.find("interpolated_identifier"))
        .or_else(|| {
            // `${name}` holds the expression between its braces, which the grammar keeps as
            // ordinary children rather than wrapping.
            node.find("interpolation")?
                .children()
                .into_iter()
                .find(|child| !matches!(child.kind(), "${" | "}" | "{"))
        })
}

fn outside(node: Node<'_>, path: &std::path::Path, instead: &str) -> Diagnostic {
    read_tree::outside_subset(path, node.span(), node.text().trim(), instead)
}

/// `weftSafeTop` and `weftSafeBottom`: the room the device itself takes at an edge.
fn inset(name: &str, span: Span) -> Option<Expr> {
    // Whether somebody asked for less movement is the other thing only the platform knows, and it
    // is read by the same name on every platform.
    if name == "weftStillPreferred" {
        return Some(Expr::StillPreferred { span });
    }
    let edge = match name.strip_prefix("weftSafe")? {
        "Top" => "top",
        "Bottom" => "bottom",
        _ => return None,
    };
    Some(Expr::Inset {
        edge: edge.to_owned(),
        span,
    })
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::*;
    use crate::parse;

    /// Read the one expression a `Text(...)` call holds.
    fn expression(source: &str, scope: &Scope) -> Result<Expr, Diagnostic> {
        let whole = format!("@Composable\nfun S() {{\n    Text({source})\n}}\n");
        let cursor = parse(&whole).expect("the grammar rejected the snippet");
        let argument = cursor
            .root()
            .find_all("call_expression")
            .into_iter()
            .find(|node| node.text().starts_with("Text("))
            .and_then(|call| call.child_of("value_arguments"))
            .and_then(|values| values.children_of("value_argument").first().copied())
            .expect("no argument");
        read(argument, scope, Path::new("S.ui.kt"))
    }

    fn scope() -> Scope {
        let mut scope = Scope::new();
        scope.bind("post", Binding::Prop);
        scope.bind("count", Binding::Prop);
        scope.bind("expanded", Binding::State);
        scope
    }

    #[test]
    fn reads_literals() {
        assert_eq!(expression("\"hi\"", &scope()).unwrap().to_string(), "'hi'");
        assert_eq!(expression("3", &scope()).unwrap().to_string(), "3");
        assert_eq!(expression("true", &scope()).unwrap().to_string(), "true");
        assert_eq!(expression("null", &scope()).unwrap().to_string(), "nothing");
        assert_eq!(
            expression("Dp.Unspecified", &scope()).unwrap().to_string(),
            "nothing"
        );
    }

    #[test]
    fn reads_a_property_and_binds_it() {
        let expr = expression("post.title", &scope()).unwrap();
        assert_eq!(expr.to_string(), "post.title");
        assert!(!expr.has_unresolved());
    }

    #[test]
    fn reads_a_token_as_a_token() {
        let expr = expression("WeftSpace.md", &scope()).unwrap();
        assert_eq!(expr.to_string(), "space.md");
    }

    #[test]
    fn reads_arithmetic_comparison_and_the_elvis_operator() {
        assert_eq!(
            expression("count + 1", &scope()).unwrap().to_string(),
            "count + 1"
        );
        assert_eq!(
            expression("count == 0", &scope()).unwrap().to_string(),
            "count == 0"
        );
        assert_eq!(
            expression("!expanded", &scope()).unwrap().to_string(),
            "!expanded"
        );
        assert_eq!(
            expression("post ?: \"none\"", &scope())
                .unwrap()
                .to_string(),
            "post ?? 'none'"
        );
    }

    #[test]
    fn reads_if_as_an_expression() {
        let expr = expression("if (expanded) 1 else 3", &scope()).unwrap();
        assert_eq!(expr.to_string(), "expanded ? 1 : 3");
    }

    #[test]
    fn reads_the_calls_in_their_kotlin_spelling() {
        assert_eq!(
            expression("post.size", &scope()).unwrap().to_string(),
            "post.count"
        );
        assert_eq!(
            expression("post.title.uppercase()", &scope())
                .unwrap()
                .to_string(),
            "post.title.uppercase"
        );
        assert_eq!(
            expression("minOf(count, 3)", &scope()).unwrap().to_string(),
            "count.min(3)"
        );
        assert_eq!(
            expression("count.coerceIn(0, 9)", &scope())
                .unwrap()
                .to_string(),
            "count.clamp(0, 9)"
        );
    }

    #[test]
    fn a_call_weft_does_not_know_names_the_alternative() {
        let error = expression("post.title.split(\",\")", &scope()).unwrap_err();
        assert!(
            error.help.as_deref().unwrap().contains("view model"),
            "{error:?}"
        );
    }
}
