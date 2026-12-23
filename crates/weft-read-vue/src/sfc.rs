//! Splitting a Vue single-file component into its blocks.
//!
//! Weft reads `<template>` and `<script setup>`. A `<style>` block is read only to report that
//! styling comes from tokens, because free-form CSS has no meaning in `SwiftUI` or Compose.

use weft_diag::{Code, Diagnostic, Span};

/// One top-level block of a single-file component.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Block {
    /// The tag name, such as `template`.
    pub name: String,
    /// The attributes on the opening tag, as written.
    pub attributes: Vec<(String, Option<String>)>,
    /// The bytes between the tags.
    pub span: Span,
}

impl Block {
    /// Whether the block carries a bare attribute, such as `setup`.
    pub fn has(&self, name: &str) -> bool {
        self.attributes.iter().any(|(key, _)| key == name)
    }

    /// The value of an attribute, when it has one.
    pub fn attribute(&self, name: &str) -> Option<&str> {
        self.attributes
            .iter()
            .find(|(key, _)| key == name)
            .and_then(|(_, value)| value.as_deref())
    }
}

/// The blocks a component is made of.
#[derive(Clone, Debug, Default)]
pub struct Sfc {
    /// The template block.
    pub template: Option<Block>,
    /// The `<script setup>` block.
    pub script: Option<Block>,
    /// Any `<style>` blocks, which Weft reports rather than reads.
    pub styles: Vec<Block>,
}

/// Split `text` into blocks, reporting a block that appears twice.
pub fn split(path: &std::path::Path, text: &str) -> (Sfc, Vec<Diagnostic>) {
    let mut sfc = Sfc::default();
    let mut diagnostics = Vec::new();
    let bytes = text.as_bytes();
    let mut i = 0usize;

    while i < bytes.len() {
        if bytes[i] != b'<' || text[i..].starts_with("<!--") {
            if text[i..].starts_with("<!--") {
                i = text[i..].find("-->").map_or(bytes.len(), |end| i + end + 3);
                continue;
            }
            i += 1;
            continue;
        }
        let Some(open_end) = text[i..].find('>').map(|end| i + end) else {
            break;
        };
        let inside = &text[i + 1..open_end];
        let name: String = inside
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric() || *c == '-')
            .collect();
        if !matches!(name.as_str(), "template" | "script" | "style") {
            i = open_end + 1;
            continue;
        }

        let attributes = parse_attributes(&inside[name.len()..]);
        let body_start = open_end + 1;
        let close = format!("</{name}");
        let Some(body_end) = find_close(text, body_start, &close) else {
            diagnostics.push(
                Diagnostic::error(Code::UnclosedTag)
                    .message(format!("`<{name}>` is never closed"))
                    .at(
                        path,
                        Span::new(as_u32(i), as_u32(open_end + 1)),
                        "opened here",
                    ),
            );
            break;
        };

        let block = Block {
            name: name.clone(),
            attributes,
            span: Span::new(as_u32(body_start), as_u32(body_end)),
        };
        let slot = match name.as_str() {
            "template" => &mut sfc.template,
            "script" => &mut sfc.script,
            _ => {
                sfc.styles.push(block);
                i = body_end + close.len() + 1;
                continue;
            }
        };
        if slot.is_some() {
            diagnostics.push(
                Diagnostic::error(Code::DuplicateBlock)
                    .message(format!("`<{name}>` appears twice"))
                    .at(
                        path,
                        Span::new(as_u32(i), as_u32(open_end + 1)),
                        "and again here",
                    ),
            );
        } else {
            *slot = Some(block);
        }
        i = body_end + close.len() + 1;
    }

    (sfc, diagnostics)
}

/// The end of a block's body, counting nested tags of the same name so a `<template #compact>`
/// inside a `<template>` does not close the one above it.
fn find_close(text: &str, from: usize, close: &str) -> Option<usize> {
    let name = &close[2..];
    let open = format!("<{name}");
    let mut depth = 0usize;
    let mut i = from;
    while i < text.len() {
        let rest = &text[i..];
        if rest.starts_with("<!--") {
            i += rest.find("-->").map_or(rest.len(), |end| end + 3);
            continue;
        }
        if rest.starts_with(close) {
            if depth == 0 {
                return Some(i);
            }
            depth -= 1;
            i += close.len();
            continue;
        }
        if rest.starts_with(&open) {
            // A tag that closes itself never opens a level.
            let tag_end = rest.find('>').map_or(rest.len(), |end| end + 1);
            let next = rest[open.len()..tag_end].chars().next().unwrap_or('>');
            if !next.is_alphanumeric() && next != '-' && !rest[..tag_end].ends_with("/>") {
                depth += 1;
            }
            i += tag_end;
            continue;
        }
        i += rest.chars().next().map_or(1, char::len_utf8);
    }
    None
}

/// The attributes on an opening tag, each a name and an optional quoted value.
fn parse_attributes(text: &str) -> Vec<(String, Option<String>)> {
    let mut attributes = Vec::new();
    let mut chars = text.char_indices().peekable();
    while let Some((_, c)) = chars.peek().copied() {
        if c.is_whitespace() || c == '/' {
            chars.next();
            continue;
        }
        let mut name = String::new();
        while let Some((_, c)) = chars.peek().copied() {
            if c.is_whitespace() || c == '=' || c == '/' {
                break;
            }
            name.push(c);
            chars.next();
        }
        if name.is_empty() {
            break;
        }
        let mut value = None;
        if let Some((_, '=')) = chars.peek().copied() {
            chars.next();
            if let Some((_, quote)) = chars.peek().copied()
                && (quote == '"' || quote == '\'')
            {
                chars.next();
                let mut collected = String::new();
                for (_, c) in chars.by_ref() {
                    if c == quote {
                        break;
                    }
                    collected.push(c);
                }
                value = Some(collected);
            }
        }
        attributes.push((name, value));
    }
    attributes
}

fn as_u32(value: usize) -> u32 {
    u32::try_from(value).unwrap_or(u32::MAX)
}
