//! The resolve pass: every token named in a component exists, and fits where it is used.

use diag::{Code, Diagnostic, Span};
use ir::{Component, Expr, Node, TextPart, TokenKind, TokenRef, Value};
use tokens::TokenSet;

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

    component.body.visit(&mut |node| match node {
        Node::Element { element } => {
            for attribute in &element.attributes {
                let wanted = group_of(&attribute.name);
                for (_, value) in attribute.value.entries() {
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
