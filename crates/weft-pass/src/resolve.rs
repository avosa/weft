//! The resolve pass: every token named in a component exists, and fits where it is used.

use weft_diag::{Code, Diagnostic, Span};
use weft_ir::{Component, Node, TextPart, TokenKind, TokenRef, Value};
use weft_tokens::TokenSet;

/// Which token group an attribute takes, so a colour never lands on a spacing property.
fn group_of(attribute: &str) -> Option<TokenKind> {
    Some(match attribute {
        "spacing" | "padding" | "padding-top" | "padding-bottom" | "padding-leading"
        | "padding-trailing" | "gap" | "inset" | "size" | "height" => TokenKind::Dimension,
        "background" | "foreground" | "color" | "tint" | "border-color" => TokenKind::Color,
        "type" | "text-style" => TokenKind::Typography,
        "radius" | "corner-radius" => TokenKind::Radius,
        "duration" | "animation" => TokenKind::Duration,
        "opacity" | "line-limit" | "columns" => TokenKind::Number,
        _ => return None,
    })
}

/// Check every token a component names.
pub fn resolve(component: &Component, tokens: &TokenSet) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();
    let path = component.source.as_path();

    let mut check = |token: &TokenRef, wanted: Option<TokenKind>, span: Span| {
        if let Err(error) = tokens.resolve(token, path, span) {
            diagnostics.push(error);
            return;
        }
        if let Some(wanted) = wanted
            && let Err(error) = tokens.check_kind(token, wanted, path, span)
        {
            diagnostics.push(error);
        }
    };

    for computed in &component.computed {
        for token in computed.expr.tokens() {
            check(token, None, computed.expr.span());
        }
    }

    component.body.visit(&mut |node| match node {
        Node::Element { element } => {
            for attribute in &element.attributes {
                let wanted = group_of(&attribute.name);
                for (_, value) in attribute.value.entries() {
                    match value {
                        Value::Token { token } => check(token, wanted, attribute.span),
                        Value::Expr { expr } => {
                            for token in expr.tokens() {
                                check(token, wanted, attribute.span);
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
                        check(token, None, expr.span());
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
