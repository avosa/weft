//! The resolve pass: every token named in a component exists, and fits where it is used.

use diag::{Code, Diagnostic, Span};
use ir::{Component, Expr, Node, Primitive, TextPart, TokenKind, TokenRef, Value};
use tokens::{TokenSet, TokenValue};

/// Which token group an attribute takes, so a colour never lands on a spacing property.
fn group_of(attribute: &str) -> Option<TokenKind> {
    Some(match attribute {
        "spacing" | "padding" | "padding-top" | "padding-bottom" | "padding-leading"
        | "padding-trailing" | "gap" | "inset" | "size" | "height" => TokenKind::Dimension,
        // `background` takes a fill, which may be a gradient; the rest take a colour only.
        "background" | "foreground" | "color" | "tint" | "border-color" => TokenKind::Color,
        "type" | "text-style" => TokenKind::Typography,
        "radius" | "corner-radius" => TokenKind::Radius,
        "duration" | "animation" => TokenKind::Duration,
        "opacity" | "line-limit" | "columns" => TokenKind::Number,
        _ => return None,
    })
}

/// Whether an attribute is a visual position a literal may not stand in: the value is drawn, so it
/// is a token on every target. A width or a height stays a number, because a fixed size is
/// geometry and is held to every width class elsewhere.
fn refuses_literal(attribute: &str) -> bool {
    matches!(
        attribute,
        "spacing"
            | "padding"
            | "padding-top"
            | "padding-bottom"
            | "padding-leading"
            | "padding-trailing"
            | "gap"
            | "radius"
            | "corner-radius"
            | "duration"
            | "animation"
            | "background"
            | "foreground"
            | "color"
            | "tint"
            | "border-color"
    )
}

/// Whether a static attribute value is a literal rather than a name: a hex colour or a number.
fn keyword_is_literal(keyword: &str) -> bool {
    keyword.starts_with('#') || keyword.parse::<f64>().is_ok()
}

/// A literal written where a token belongs, as it was written.
fn literal_written(expr: &Expr) -> Option<String> {
    match expr {
        Expr::Int { value, .. } => Some(value.to_string()),
        Expr::Number { value, .. } => Some(value.to_string()),
        Expr::Text { value, .. } => Some(format!("\"{value}\"")),
        _ => None,
    }
}

/// A token in the wanted group holding exactly the value a literal wrote, when one does.
fn same_valued(tokens: &TokenSet, wanted: TokenKind, expr: &Expr) -> Option<TokenRef> {
    let number = match expr {
        Expr::Int { value, .. } => f64::from(i32::try_from(*value).ok()?),
        Expr::Number { value, .. } => *value,
        _ => return None,
    };
    tokens
        .iter()
        .map(|(token, _)| token)
        .find(|token| {
            tokens.base(token).is_some_and(|value| {
                value.fits(wanted)
                    && match value {
                        TokenValue::Dimension { value } | TokenValue::Number { value } => {
                            (*value - number).abs() < f64::EPSILON
                        }
                        TokenValue::Duration { milliseconds } => {
                            (*milliseconds - number).abs() < f64::EPSILON
                        }
                        _ => false,
                    }
            })
        })
        .cloned()
}

/// The error for a literal standing in a visual position of `attribute`, when one does.
fn literal_in(
    path: &std::path::Path,
    tokens: &TokenSet,
    attribute: &ir::Attribute,
    value: &Value,
    wanted: Option<TokenKind>,
) -> Option<Diagnostic> {
    let wanted = wanted?;
    if !refuses_literal(&attribute.name) {
        return None;
    }
    let (written, suggestion) = match value {
        Value::Expr { expr } => (literal_written(expr)?, same_valued(tokens, wanted, expr)),
        Value::Keyword { keyword } if keyword_is_literal(keyword) => (format!("`{keyword}`"), None),
        _ => return None,
    };
    Some(literal_error(
        path,
        &attribute.name,
        &written,
        wanted,
        suggestion,
        attribute.span,
    ))
}

/// The error for a literal in a visual position, naming the token that holds its value.
fn literal_error(
    path: &std::path::Path,
    attribute: &str,
    written: &str,
    wanted: TokenKind,
    suggestion: Option<TokenRef>,
    span: Span,
) -> Diagnostic {
    let diagnostic = Diagnostic::error(Code::LiteralInVisualPosition)
        .message(format!(
            "`{attribute}` takes a {} token, and {written} is written here",
            wanted.prefix()
        ))
        .at(path, span, "here");
    match suggestion {
        Some(token) => diagnostic.help(format!("`{}` holds this value", token.written())),
        None => diagnostic.help(format!("name a token from the `{}` group", wanted.prefix())),
    }
}

/// Whether an attribute takes a fill, which may be a gradient rather than a flat colour. Only a
/// background does: a word is drawn in a colour, and Compose has no brush to give one.
fn is_fill(attribute: &str) -> bool {
    attribute == "background"
}

/// Check every token a component names.
pub fn resolve(component: &Component, tokens: &TokenSet) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();
    let path = component.source.as_path();

    let mut check = |token: &TokenRef, wanted: Option<TokenKind>, fill: bool, span: Span| {
        if let Err(error) = tokens.resolve(token, path, span) {
            diagnostics.push(error);
            return;
        }
        // A fill may be a colour or a gradient, which is why the one is checked against the other
        // before it is refused. Text takes only a colour: Compose draws a word in a colour and has
        // no brush to give it.
        if fill
            && tokens
                .check_kind(token, TokenKind::Gradient, path, span)
                .is_ok()
        {
            return;
        }
        if let Some(wanted) = wanted
            && let Err(error) = tokens.check_kind(token, wanted, path, span)
        {
            diagnostics.push(error);
        }
    };

    // Attributes are checked against the kind their property takes, below; the walk over every
    // expression skips them so a wrong name is said once.
    let mut attribute_exprs: std::collections::HashSet<*const Expr> =
        std::collections::HashSet::new();
    component.body.visit(&mut |node| {
        if let Node::Element { element } = node {
            for attribute in &element.attributes {
                for (_, value) in attribute.value.entries() {
                    if let Value::Expr { expr } = value {
                        attribute_exprs.insert(std::ptr::from_ref::<Expr>(expr));
                    }
                }
            }
        }
    });

    // A token is checked wherever an expression can name one: a prop's default, a state's
    // starting value, a computed, and every expression the body carries, the attributes among
    // them, so an unknown name never reaches a generated file as a reference nothing defines.
    for prop in &component.props {
        if let Some(default) = &prop.default {
            for token in default.tokens() {
                check(token, None, false, default.span());
            }
        }
    }
    for state in &component.state {
        for token in state.initial.tokens() {
            check(token, None, false, state.initial.span());
        }
    }
    for computed in &component.computed {
        for token in computed.expr.tokens() {
            check(token, None, false, computed.expr.span());
        }
    }
    component.body.visit_exprs(&mut |expr| {
        if !attribute_exprs.contains(&std::ptr::from_ref::<Expr>(expr)) {
            for token in expr.tokens() {
                check(token, None, false, expr.span());
            }
        }
    });

    let mut literals = Vec::new();
    component.body.visit(&mut |node| match node {
        Node::Element { element } => {
            for attribute in &element.attributes {
                let wanted = group_of(&attribute.name);
                for (_, value) in attribute.value.entries() {
                    literals.extend(literal_in(path, tokens, attribute, value, wanted));
                    match value {
                        Value::Token { token } => {
                            check(token, wanted, is_fill(&attribute.name), attribute.span);
                        }
                        Value::Expr { expr } => {
                            for token in expr.tokens() {
                                check(token, wanted, is_fill(&attribute.name), attribute.span);
                            }
                        }
                        Value::Width { .. } | Value::Keyword { .. } => {}
                    }
                }
            }
        }
        Node::Text { parts, .. } => {
            for part in parts {
                if let TextPart::Interpolation { expr } = part {
                    for token in expr.tokens() {
                        check(token, None, false, expr.span());
                    }
                }
            }
        }
        _ => {}
    });

    diagnostics.extend(literals);
    diagnostics.extend(drawn_without(component, tokens));

    // A component that names no token at all is drawing with the platform's own defaults, which
    // is right for a leaf and wrong for a card, so it is worth saying once.
    if diagnostics.is_empty() && tokens.is_empty() && mentions_token(component) {
        diagnostics.push(
            Diagnostic::error(Code::UnknownToken)
                .message("this component names tokens, and no token file was read")
                .at(path, component.body.span(), "here")
                .help("name a DTCG file in `[design] tokens`"),
        );
    }

    diagnostics
}

/// Whether a component names any token at all.
/// A rule is drawn in `color.separator` and a waiting mark with no foreground in `color.ink`,
/// the same on every target; a project whose tokens name neither would be handed the device's
/// grey on each, which is three greys.
fn drawn_without(component: &Component, tokens: &TokenSet) -> Vec<Diagnostic> {
    let path = component.source.as_path();
    let mut out = Vec::new();
    component.body.visit(&mut |node| {
        let Node::Element { element } = node else {
            return;
        };
        // Either is drawn in the colour it is given, so only one given none falls back to a
        // token the project has to name.
        if element.attribute("foreground").is_some() || element.attribute("color").is_some() {
            return;
        }
        let needed = match element.kind.primitive() {
            Some(Primitive::Divider) => "separator",
            Some(Primitive::Progress) => "ink",
            _ => return,
        };
        let token = TokenRef::new(TokenKind::Color, needed);
        if tokens.contains(&token) {
            return;
        }
        out.push(
            Diagnostic::error(Code::DrawnWithoutToken)
                .message(format!(
                    "this `{}` is drawn in `color.{needed}`, which the tokens do not name",
                    element.kind.primitive().map_or("element", Primitive::name)
                ))
                .at(path, element.span, "drawn here")
                .help(format!(
                    "add `{needed}` to the colour tokens, in the light and in the dark"
                )),
        );
    });
    out
}

fn mentions_token(component: &Component) -> bool {
    let mut found = false;
    component.body.visit(&mut |node| {
        if let Node::Element { element } = node {
            for attribute in &element.attributes {
                for (_, value) in attribute.value.entries() {
                    if value.token().is_some() {
                        found = true;
                    }
                }
            }
        }
    });
    found
}
