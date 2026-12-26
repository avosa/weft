//! Reading a Swift expression into the Weft expression grammar.

use diag::{Diagnostic, Span};
use ir::{BinaryOp, Binding, Builtin, Expr, TokenKind, TokenRef, UnaryOp};
use read_tree::{Node, Scope};

/// Lower one expression, reporting anything outside the subset.
pub fn read(node: Node<'_>, scope: &Scope, path: &std::path::Path) -> Result<Expr, Diagnostic> {
    let span = node.span();
    match node.kind() {
        "line_string_literal" => Ok(Expr::Text {
            value: string_text(node),
            span,
        }),
        "integer_literal" => node
            .text()
            .parse()
            .map(|value| Expr::Int { value, span })
            .map_err(|_| outside(node, path, "a whole number Weft can write")),
        "real_literal" => node
            .text()
            .parse()
            .map(|value| Expr::Number { value, span })
            .map_err(|_| outside(node, path, "a number Weft can write")),
        "boolean_literal" => Ok(Expr::Bool {
            value: node.text() == "true",
            span,
        }),
        "nil_literal" | "nil" => Ok(Expr::Nothing { span }),
        "simple_identifier" => Ok(inset(node.text(), span)
            .unwrap_or_else(|| reference(node.text(), Vec::new(), scope, span))),
        // `.semibold` where a value goes: a name from whatever fixed set the position expects.
        // Swift leaves the type off, and so does Weft — the attribute it is given to says which
        // set it belongs to.
        "simple_user_type" | "user_type" if node.text().trim_start().starts_with('.') => {
            Ok(Expr::Keyword {
                keyword: node.text().trim_start().trim_start_matches('.').to_owned(),
                span,
            })
        }
        "navigation_expression" => navigation(node, scope, path),
        "call_expression" => call(node, scope, path),
        "prefix_expression" => prefix(node, scope, path),
        "additive_expression"
        | "multiplicative_expression"
        | "comparison_expression"
        | "equality_expression"
        | "conjunction_expression"
        | "disjunction_expression"
        | "nil_coalescing_expression"
        // `!=` and the other operators the grammar hands back as custom ones.
        | "infix_expression" => binary(node, scope, path),
        "ternary_expression" => ternary(node, scope, path),
        // `0 ..< n`: a run of whole numbers, which a loop walks one view per position of.
        "range_expression" => range(node, scope, path),
        "value_argument" => node
            .children()
            .into_iter()
            .find(|child| child.kind() != "value_argument_label")
            .ok_or_else(|| outside(node, path, "an argument with a value"))
            .and_then(|inner| read(inner, scope, path)),
        // Brackets carry no meaning of their own; what is inside them does.
        "tuple_expression" | "parenthesized_expression" => node
            .children()
            .first()
            .copied()
            .ok_or_else(|| outside(node, path, "an expression inside the brackets"))
            .and_then(|inner| read(inner, scope, path)),
        _ => Err(outside(
            node,
            path,
            "the subset is literals, names, properties, the ten calls, arithmetic, comparison, \
             logic and the conditional operator",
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

/// A property read, which may instead be a token such as `Space.md`.
fn navigation(node: Node<'_>, scope: &Scope, path: &std::path::Path) -> Result<Expr, Diagnostic> {
    let mut parts: Vec<String> = Vec::new();
    let mut current = node;
    while let Some(suffix) = current.child_of("navigation_suffix") {
        parts.push(
            suffix
                .find("simple_identifier")
                .map(|identifier| identifier.text().to_owned())
                .unwrap_or_default(),
        );
        let Some(inner) = current.children().into_iter().next() else {
            break;
        };
        if inner.kind() == "navigation_expression" {
            current = inner;
            continue;
        }
        parts.reverse();
        let root = inner.text();
        // A token is a group and a name, such as `WeftSpace.md`, and the group is never declared.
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

/// A property read, or one of the calls written as a property.
///
/// `items.count` is the count call, not a property called `count`. Every reader applies the same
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

/// The token group a generated enum name stands for.
pub(crate) fn token_group(name: &str) -> Option<TokenKind> {
    let suffix = name.strip_prefix("Weft")?;
    TokenKind::ALL
        .into_iter()
        .find(|kind| suffix.eq_ignore_ascii_case(kind.prefix()))
}

/// One of the ten calls, or a component, which the view reader handles instead.
fn call(node: Node<'_>, scope: &Scope, path: &std::path::Path) -> Result<Expr, Diagnostic> {
    // `Swift.min(x, 3)` and `x.coerceIn(...)` reach here as a navigation plus a suffix.
    let Some(target) = node.children().into_iter().next() else {
        return Err(outside(node, path, "a call Weft knows"));
    };
    // `-(8 * at)` is a negated sum, which the grammar reads as an operator applied to a bracketed
    // call — the operator itself is not a node. Nothing read it, so a nudge worked out from a
    // loop's own index could not be read back from the Swift a person writes.
    let written = node.text().trim();
    if target.kind() == "call_suffix"
        && let Some(operator) = written.strip_suffix(target.text().trim())
        && matches!(operator.trim(), "-" | "!")
    {
        let inner = target
            .children()
            .into_iter()
            .next()
            .ok_or_else(|| outside(node, path, "an expression inside the brackets"))?;
        let inner = inner.children().into_iter().next_back().unwrap_or(inner);
        let operand = read(inner, scope, path)?;
        return Ok(if operator.trim() == "-" {
            Expr::negated(operand, node.span())
        } else {
            Expr::Unary {
                op: UnaryOp::Not,
                operand: Box::new(operand),
                span: node.span(),
            }
        });
    }
    let arguments: Vec<Node<'_>> = node
        .child_of("call_suffix")
        .and_then(|suffix| suffix.child_of("value_arguments"))
        .map(|values| values.children_of("value_argument"))
        .unwrap_or_default();

    // `keys[0]` is a call whose suffix is written in square brackets: one item out of a list,
    // which every language spells the same way.
    if let Some(suffix) = node.child_of("call_suffix")
        && suffix.text().trim_start().starts_with('[')
        && let Some(index) = arguments.first()
    {
        return Ok(Expr::Index {
            list: Box::new(read(target, scope, path)?),
            index: Box::new(read(*index, scope, path)?),
            span: node.span(),
        });
    }

    if target.kind() == "navigation_expression"
        && let Some(suffix) = target.child_of("navigation_suffix")
        && let Some(name) = suffix.find("simple_identifier")
        && let Some(builtin) = builtin_of(name.text())
    {
        let receiver = target
            .children()
            .into_iter()
            .next()
            .ok_or_else(|| outside(node, path, "something to call it on"))?;
        let mut args = Vec::new();
        for argument in &arguments {
            args.push(read(*argument, scope, path)?);
        }
        return Ok(Expr::Call {
            builtin,
            receiver: Box::new(read(receiver, scope, path)?),
            args,
            span: node.span(),
        });
    }

    // `t("key")` is a translated phrase, which the app already carries a `t` for.
    if target.kind() == "simple_identifier" && target.text() == "t" {
        return translation(node, &arguments, scope, path);
    }

    // `String(x)` is how Swift writes the text call.
    if target.kind() == "simple_identifier" && target.text() == "String" {
        let receiver = arguments
            .first()
            .ok_or_else(|| outside(node, path, "a value to turn into text"))?;
        return Ok(Expr::Call {
            builtin: Builtin::Text,
            receiver: Box::new(read(*receiver, scope, path)?),
            args: Vec::new(),
            span: node.span(),
        });
    }

    Err(outside(
        node,
        path,
        "move the work to a view model and pass the result in as a property",
    ))
}

/// `t("key")`, and `t("key", ["name": value])` where the phrase names holes.
fn translation(
    node: Node<'_>,
    arguments: &[Node<'_>],
    scope: &Scope,
    path: &std::path::Path,
) -> Result<Expr, Diagnostic> {
    let key = arguments
        .first()
        .and_then(|argument| argument.find("line_string_literal"))
        .map(string_text)
        .ok_or_else(|| outside(node, path, "a translation takes the key as a plain string"))?;

    // The grammar keeps a dictionary's keys and values as alternating children rather than
    // wrapping each pair, so the pairs are read two at a time.
    let mut holes = Vec::new();
    if let Some(dictionary) = arguments.get(1).and_then(|a| a.find("dictionary_literal")) {
        let parts: Vec<Node<'_>> = dictionary
            .children()
            .into_iter()
            .filter(|child| !matches!(child.kind(), "[" | "]" | ":" | ","))
            .collect();
        for pair in parts.chunks(2) {
            let [name, value] = pair else { continue };
            holes.push((string_text(*name), read(*value, scope, path)?));
        }
    }
    Ok(Expr::Translation {
        key,
        holes,
        span: node.span(),
    })
}

/// The call a Swift spelling stands for.
fn builtin_of(name: &str) -> Option<Builtin> {
    Some(match name {
        "count" => Builtin::Count,
        "isEmpty" => Builtin::IsEmpty,
        "trimmingCharacters" => Builtin::Trim,
        "uppercased" => Builtin::Uppercase,
        "lowercased" => Builtin::Lowercase,
        "rounded" => Builtin::Round,
        other => Builtin::from_name(other)?,
    })
}

/// A run of whole numbers, counted up to but not including its end.
fn range(node: Node<'_>, scope: &Scope, path: &std::path::Path) -> Result<Expr, Diagnostic> {
    let text = node.text();
    if !text.contains("..<") {
        return Err(outside(
            node,
            path,
            "a range written `a ..< b`, whose end is not drawn",
        ));
    }
    let children = node.children();
    let (Some(start), Some(end)) = (children.first().copied(), children.last().copied()) else {
        return Err(outside(node, path, "both ends of the range"));
    };
    Ok(Expr::Range {
        start: Box::new(read(start, scope, path)?),
        end: Box::new(read(end, scope, path)?),
        span: node.span(),
    })
}

/// A unary operation.
fn prefix(node: Node<'_>, scope: &Scope, path: &std::path::Path) -> Result<Expr, Diagnostic> {
    let text = node.text();
    // `.semibold` where a value goes: a name from whatever fixed set the position expects. Swift
    // leaves the type off, and so does Weft — the attribute it is given to says which set it is.
    if let Some(name) = text.trim().strip_prefix('.')
        && !name.is_empty()
        && name.chars().all(|c| c.is_ascii_alphanumeric())
    {
        return Ok(Expr::Keyword {
            keyword: name.to_owned(),
            span: node.span(),
        });
    }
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
    // The grammar nests a run of operators to the right whatever they are, so `a == 1 && b == 2`
    // arrives as `a == (1 && (b == 2))`. Weft reads the whole run and rebuilds it by precedence,
    // because the tree the grammar gives is not the tree the expression means.
    let mut operands: Vec<Node<'_>> = Vec::new();
    let mut operators: Vec<(BinaryOp, Span)> = Vec::new();
    flatten(node, &mut operands, &mut operators, path)?;

    let mut values = Vec::with_capacity(operands.len());
    for operand in &operands {
        values.push(read(*operand, scope, path)?);
    }
    Ok(regroup(&mut values, &mut operators, 0, node.span()))
}

/// Read a right-nested run of binary operators into its operands and its operators, in order.
fn flatten<'a>(
    node: Node<'a>,
    operands: &mut Vec<Node<'a>>,
    operators: &mut Vec<(BinaryOp, Span)>,
    path: &std::path::Path,
) -> Result<(), Diagnostic> {
    let children = node.children();
    let (Some(left), Some(right)) = (children.first().copied(), children.last().copied()) else {
        return Err(outside(node, path, "two operands"));
    };
    let between = &node.text()[left.text().len()..node.text().len() - right.text().len()];
    let op = operator(between.trim())
        .ok_or_else(|| outside(node, path, "an operator Weft can write on every platform"))?;
    operands.push(left);
    operators.push((op, node.span()));
    if is_binary(right.kind()) {
        return flatten(right, operands, operators, path);
    }
    operands.push(right);
    Ok(())
}

/// Whether a node kind is one of the grammar's binary runs.
fn is_binary(kind: &str) -> bool {
    matches!(
        kind,
        "additive_expression"
            | "multiplicative_expression"
            | "comparison_expression"
            | "equality_expression"
            | "conjunction_expression"
            | "disjunction_expression"
            | "nil_coalescing_expression"
            | "infix_expression"
    )
}

/// Build the tree the operators mean, tightest first.
fn regroup(
    values: &mut Vec<Expr>,
    operators: &mut Vec<(BinaryOp, Span)>,
    lowest: u8,
    span: Span,
) -> Expr {
    let mut left = values.remove(0);
    while let Some(&(op, _)) = operators.first() {
        if op.precedence() < lowest {
            break;
        }
        operators.remove(0);
        // Everything binding tighter than this operator belongs to its right-hand side.
        let right = regroup(values, operators, op.precedence() + 1, span);
        left = Expr::compared(op, left, right, span);
    }
    left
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
        "??" => BinaryOp::Coalesce,
        _ => return None,
    })
}

/// A choice between two values.
fn ternary(node: Node<'_>, scope: &Scope, path: &std::path::Path) -> Result<Expr, Diagnostic> {
    let children = node.children();
    if children.len() < 3 {
        return Err(outside(
            node,
            path,
            "a condition, a value and another value",
        ));
    }
    // `a ? x : b ? y : z` reaches here as one flat list, and Swift reads it from the right:
    // `a ? x : (b ? y : z)`. Taking the first three and stopping made the second condition the
    // first one's alternative, so a colour chosen between three read as a condition on a colour.
    let mut parts = Vec::with_capacity(children.len());
    for child in &children {
        parts.push(read(*child, scope, path)?);
    }
    let mut folded = parts.pop().expect("at least three parts");
    while parts.len() >= 2 {
        let then = parts.pop().expect("a value");
        let condition = parts.pop().expect("a condition");
        folded = Expr::Conditional {
            condition: Box::new(condition),
            then: Box::new(then),
            otherwise: Box::new(folded),
            span: node.span(),
        };
    }
    // The grammar also nests `a ? x : b ? y : z` to the left — as `(a ? x : b) ? y : z` — which is
    // not what Swift reads it as. A choice is only ever a condition when somebody bracketed it,
    // and the source says whether they did.
    if !node.text().trim_start().starts_with('(') {
        folded = rightward(folded, node.span());
    }
    Ok(folded)
}

/// Re-associate a choice whose condition is itself a choice, which is the grammar's nesting rather
/// than the language's.
fn rightward(expr: Expr, span: Span) -> Expr {
    let Expr::Conditional {
        condition,
        then,
        otherwise,
        ..
    } = expr
    else {
        return expr;
    };
    let Expr::Conditional {
        condition: inner_condition,
        then: inner_then,
        otherwise: inner_otherwise,
        ..
    } = *condition
    else {
        return Expr::Conditional {
            condition,
            then,
            otherwise,
            span,
        };
    };
    rightward(
        Expr::Conditional {
            condition: inner_condition,
            then: inner_then,
            otherwise: Box::new(Expr::Conditional {
                condition: inner_otherwise,
                then,
                otherwise,
                span,
            }),
            span,
        },
        span,
    )
}

/// The text a string literal holds, with its quotes and interpolation removed.
pub fn string_text(node: Node<'_>) -> String {
    node.find_all("line_str_text")
        .into_iter()
        .map(|part| part.text())
        .collect::<String>()
}

fn outside(node: Node<'_>, path: &std::path::Path, instead: &str) -> Diagnostic {
    read_tree::outside_subset(path, node.span(), node.text().trim(), instead)
}

/// `weftSafeTop` and `weftSafeBottom`: the room the device itself takes at an edge, which only the
/// platform knows and every platform answers for.
pub(crate) fn inset(name: &str, span: diag::Span) -> Option<Expr> {
    // Whether somebody asked for less movement is the other thing only the platform knows, and it
    // is read by the same name on every platform.
    if name == "weftStillPreferred" {
        return Some(Expr::StillPreferred { span });
    }
    let edge = name.strip_prefix("weftSafe")?;
    let edge = match edge {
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
        let whole = format!(
            "struct S: WeftComponent {{\n  var body: some View {{\n    Text({source})\n  }}\n}}\n"
        );
        let cursor = parse(&whole).expect("the grammar rejected the snippet");
        let call = cursor
            .root()
            .find_all("call_expression")
            .into_iter()
            .find(|node| node.text().starts_with("Text("))
            .expect("no Text call");
        let argument = call
            .child_of("call_suffix")
            .and_then(|suffix| suffix.child_of("value_arguments"))
            .and_then(|values| values.children_of("value_argument").first().copied())
            .expect("no argument");
        read(argument, scope, Path::new("S.ui.swift"))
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
        assert_eq!(expression("nil", &scope()).unwrap().to_string(), "nothing");
    }

    #[test]
    fn reads_a_property_and_binds_it() {
        let expr = expression("post.title", &scope()).unwrap();
        assert_eq!(expr.to_string(), "post.title");
        assert!(!expr.has_unresolved());
    }

    #[test]
    fn a_name_nothing_declares_is_left_for_the_check_pass() {
        let expr = expression("mystery", &scope()).unwrap();
        assert!(expr.has_unresolved());
    }

    #[test]
    fn reads_a_token_as_a_token() {
        let expr = expression("WeftSpace.md", &scope()).unwrap();
        assert_eq!(expr.to_string(), "space.md");
        assert_eq!(expr.tokens().len(), 1);
    }

    #[test]
    fn reads_arithmetic_and_comparison() {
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
    }

    #[test]
    fn reads_the_conditional_operator() {
        let expr = expression("expanded ? 1 : 3", &scope()).unwrap();
        assert_eq!(expr.to_string(), "expanded ? 1 : 3");
    }

    #[test]
    fn reads_the_calls_in_their_swift_spelling() {
        assert_eq!(
            expression("post.count", &scope()).unwrap().to_string(),
            "post.count"
        );
        assert_eq!(
            expression("post.title.uppercased()", &scope())
                .unwrap()
                .to_string(),
            "post.title.uppercase"
        );
        assert_eq!(
            expression("String(count)", &scope()).unwrap().to_string(),
            "count.text"
        );
    }

    #[test]
    fn a_call_weft_does_not_know_names_the_alternative() {
        let error = expression("post.title.split(separator: \",\")", &scope()).unwrap_err();
        assert!(
            error.help.as_deref().unwrap().contains("view model"),
            "{error:?}"
        );
    }
}
