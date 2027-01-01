//! The contrast pass: a word or a glyph drawn on a ground stands far enough from it to be read,
//! in the light and in the dark.

use diag::{Code, Diagnostic};
use ir::{Component, Node, Primitive, Theme, TokenKind, TokenRef, Value, WidthClass};
use tokens::{Color, TokenSet, TokenValue};

/// The least a word may stand from its ground, which is what readers of every size are owed;
/// a large or a bold word is read at three.
const LEAST: f64 = 4.5;
const LEAST_LARGE: f64 = 3.0;

/// Every text whose foreground and nearest ground are both named tokens, checked in both
/// appearances. A ground nobody named is not judged: the platform's own is not Weft's to read.
pub fn check(component: &Component, tokens: &TokenSet) -> Vec<Diagnostic> {
    let mut out = Vec::new();
    let mut grounds: Vec<TokenRef> = Vec::new();
    walk(&component.body, tokens, component, &mut grounds, &mut out);
    out
}

fn walk(
    node: &Node,
    tokens: &TokenSet,
    component: &Component,
    grounds: &mut Vec<TokenRef>,
    out: &mut Vec<Diagnostic>,
) {
    match node {
        Node::Element { element } => {
            let ground = element
                .attribute("background")
                .and_then(|a| a.value.base())
                .and_then(Value::token)
                .filter(|t| t.kind == TokenKind::Color)
                .cloned();
            if let Some(ground) = &ground {
                grounds.push(ground.clone());
            }
            if element.kind.primitive() == Some(Primitive::Text)
                && let Some(ink) = element
                    .attribute("foreground")
                    .and_then(|a| a.value.base())
                    .and_then(Value::token)
                && let Some(ground) = grounds.last()
            {
                let large = is_large(element, tokens);
                judge(ink, ground, large, tokens, component, element.span, out);
            }
            // A glyph is read at three to one, the way a large word is.
            if element.kind.name() == "Icon"
                && let Some(tint) = element
                    .attribute("tint")
                    .and_then(|a| a.value.base())
                    .and_then(Value::token)
                && let Some(ground) = grounds.last()
            {
                judge(tint, ground, true, tokens, component, element.span, out);
            }
            for child in &element.children {
                walk(child, tokens, component, grounds, out);
            }
            if ground.is_some() {
                grounds.pop();
            }
        }
        Node::Conditional {
            branches, fallback, ..
        } => {
            for branch in branches {
                walk(&branch.body, tokens, component, grounds, out);
            }
            if let Some(fallback) = fallback {
                walk(fallback, tokens, component, grounds, out);
            }
        }
        Node::Each { body, .. } => walk(body, tokens, component, grounds, out),
        Node::Adaptive { arms, .. } => {
            for (_, arm) in arms.entries() {
                walk(arm, tokens, component, grounds, out);
            }
        }
        Node::Fragment { children, .. } => {
            for child in children {
                walk(child, tokens, component, grounds, out);
            }
        }
        Node::Text { .. } => {}
    }
}

/// A word against its ground in each appearance; the first that falls short is said, with the
/// ratio it reached.
fn judge(
    ink: &TokenRef,
    ground: &TokenRef,
    large: bool,
    tokens: &TokenSet,
    component: &Component,
    span: diag::Span,
    out: &mut Vec<Diagnostic>,
) {
    for theme in Theme::BOTH {
        let (Some(fore), Some(back)) = (color(tokens, ink, theme), color(tokens, ground, theme))
        else {
            return;
        };
        // A translucent ground shows whatever lies under it, which nothing here can see: a pane
        // over a picture is judged by the picture, not by Weft.
        if !back.is_opaque() {
            return;
        }
        let ratio = contrast(fore, back);
        let least = if large { LEAST_LARGE } else { LEAST };
        if ratio < least {
            out.push(
                Diagnostic::warning(Code::LowContrast)
                    .message(format!(
                        "`{}` on `{}` stands {ratio:.1} to 1 apart in the {theme}, and a word is read at {least} to 1",
                        ink.written(),
                        ground.written()
                    ))
                    .at(component.source.as_path(), span, "here")
                    .help("pick a foreground and a ground that stand further apart, or set the word's own ground"),
            );
            return;
        }
    }
}

/// Whether the word is large enough to be read at three to one: eighteen points, or fourteen
/// in a bold weight, from its type token and any weight laid over it.
fn is_large(element: &ir::Element, tokens: &TokenSet) -> bool {
    let style = element
        .attribute("type")
        .or_else(|| element.attribute("text-style"))
        .and_then(|a| a.value.base())
        .and_then(Value::token)
        .and_then(|t| tokens.base(t))
        .and_then(|v| match v {
            TokenValue::Typography { typography } => Some(typography.as_ref()),
            _ => None,
        });
    let Some(style) = style else { return false };
    let bold_word = element
        .attribute("weight")
        .and_then(|a| a.value.base())
        .is_some_and(|v| match v {
            Value::Keyword { keyword } => {
                matches!(keyword.as_str(), "semibold" | "bold" | "heavy" | "black")
            }
            _ => false,
        });
    let bold = bold_word || style.weight.0 >= 600;
    style.size >= 18.0 || (bold && style.size >= 14.0)
}

fn color(tokens: &TokenSet, token: &TokenRef, theme: Theme) -> Option<Color> {
    match tokens.get(token, WidthClass::Compact, theme)? {
        TokenValue::Color { color } => Some(*color),
        _ => None,
    }
}

/// The contrast between a word and the ground it is drawn on, the word composited over the
/// ground where it is not opaque, as every platform draws it.
fn contrast(fore: Color, back: Color) -> f64 {
    let alpha = f64::from(fore.alpha) / 255.0;
    let mix = |f: u8, b: u8| -> u8 {
        let value = alpha * f64::from(f) + (1.0 - alpha) * f64::from(b);
        // Channels are bytes; the blend lands inside the byte.
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let byte = value.round().clamp(0.0, 255.0) as u8;
        byte
    };
    let drawn = Color::rgb(
        mix(fore.red, back.red),
        mix(fore.green, back.green),
        mix(fore.blue, back.blue),
    );
    let (a, b) = (drawn.luminance(), back.luminance());
    let (light, dark) = if a > b { (a, b) } else { (b, a) };
    (light + 0.05) / (dark + 0.05)
}
