//! What a component needs from the application, declared once and typed on every platform.
//!
//! An adapter is a view the platform draws. A capability is something the application *does*: take
//! a photo, take a payment, make the phone tap back. Weft owns neither, and neither can be a view,
//! so a capability is declared here and implemented natively — but the call itself is typed and
//! checked at compile time on every target, with no bridge, no string-keyed lookup and no JSON for
//! an ordinary call.
//!
//! A declaration says what goes in, what comes back, what can go wrong, and whether it can be
//! given up on. Everything else — how a camera is opened, which payment sheet appears — belongs to
//! the application, which is the half Weft never had an opinion about.

use std::collections::BTreeMap;
use std::path::Path;

use diag::{Code, Diagnostic};
use ir::Type;
use serde::{Deserialize, Serialize};

/// Everything a project declares that its components may ask the application for.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Capabilities {
    by_name: BTreeMap<String, Capability>,
}

/// One thing the application does, as a component asks for it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Capability {
    /// What it is for, carried into the generated code so the application knows what it is
    /// implementing.
    pub doc: String,
    /// What goes in, by parameter name, in the order written.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub takes: Vec<Parameter>,
    /// What comes back, where anything does.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gives: Option<String>,
    /// What can go wrong, as the names an application answers with.
    ///
    /// A capability with none cannot fail, and the generated signature says so rather than
    /// leaving every caller to wonder.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub fails: Vec<String>,
    /// Whether it takes long enough to be given up on, which decides whether the generated
    /// signature carries cancellation.
    #[serde(default)]
    pub cancellable: bool,
}

/// One value a capability takes.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Parameter {
    /// What it is called at the call site.
    pub name: String,
    /// What it is, in the words Weft types everything else in.
    pub takes: String,
}

impl Capabilities {
    /// Nothing declared.
    pub fn new() -> Self {
        Self::default()
    }

    /// What a name was declared as.
    pub fn get(&self, name: &str) -> Option<&Capability> {
        self.by_name.get(name)
    }

    /// Whether a name is declared.
    pub fn contains(&self, name: &str) -> bool {
        self.by_name.contains_key(name)
    }

    /// Every declared name, in order.
    pub fn names(&self) -> impl Iterator<Item = &str> {
        self.by_name.keys().map(String::as_str)
    }

    /// How many are declared.
    pub fn len(&self) -> usize {
        self.by_name.len()
    }

    /// Whether none are declared.
    pub fn is_empty(&self) -> bool {
        self.by_name.is_empty()
    }

    /// Declare one.
    pub fn insert(&mut self, name: impl Into<String>, capability: Capability) {
        self.by_name.insert(name.into(), capability);
    }

    /// Read one declaration file, checking that every type named is one Weft can write.
    pub fn absorb(&mut self, path: &Path, text: &str) -> Vec<Diagnostic> {
        let declared: BTreeMap<String, Capability> = match toml::from_str(text) {
            Ok(declared) => declared,
            Err(error) => {
                return vec![
                    Diagnostic::error(Code::CapabilityInvalid)
                        .message(error.message().to_owned())
                        .at(path, span_of(text, error.span()), "here")
                        .help(
                            "a capability is `[Name]` with `doc`, and any of `takes`, `gives`, \
                             `fails` and `cancellable`",
                        ),
                ];
            }
        };
        let mut diagnostics = Vec::new();
        for (name, capability) in declared {
            if capability.doc.trim().is_empty() {
                diagnostics.push(
                    Diagnostic::error(Code::CapabilityInvalid)
                        .message(format!("`{name}` says nothing about what it is for"))
                        .at(path, key_span(text, &name), "declared here")
                        .help(
                            "write `doc = \"...\"`: the application reads it where it implements \
                             this",
                        ),
                );
            }
            for parameter in &capability.takes {
                if read_type(&parameter.takes).is_none() {
                    diagnostics.push(unknown_type(
                        path,
                        text,
                        &name,
                        &parameter.name,
                        &parameter.takes,
                    ));
                }
            }
            if let Some(gives) = &capability.gives
                && read_type(gives).is_none()
            {
                diagnostics.push(unknown_type(path, text, &name, "gives", gives));
            }
            self.insert(name, capability);
        }
        diagnostics
    }

    /// Read every declaration file in a directory.
    pub fn load(directory: &Path) -> (Self, Vec<Diagnostic>) {
        let mut out = Self::new();
        let mut diagnostics = Vec::new();
        let Ok(entries) = std::fs::read_dir(directory) else {
            return (out, diagnostics);
        };
        let mut files: Vec<_> = entries
            .filter_map(Result::ok)
            .map(|entry| entry.path())
            .filter(|path| path.extension().is_some_and(|e| e == "toml"))
            .collect();
        files.sort();
        for path in files {
            let Ok(text) = std::fs::read_to_string(&path) else {
                continue;
            };
            diagnostics.extend(out.absorb(&path, &text));
        }
        (out, diagnostics)
    }
}

impl Capability {
    /// Every type this capability names, so an emitter can import what it has to.
    pub fn types(&self) -> Vec<Type> {
        let mut out: Vec<Type> = self
            .takes
            .iter()
            .filter_map(|parameter| read_type(&parameter.takes))
            .collect();
        if let Some(gives) = self.gives.as_deref()
            && let Some(ty) = read_type(gives)
        {
            out.push(ty);
        }
        out
    }
}

/// A type as a capability declaration writes it, which is how a component writes one.
///
/// A model the application owns is named as itself, the same as it is in a component's signature:
/// what a camera gives back is the application's `Photo`, not a shape Weft invented.
pub fn read_type(written: &str) -> Option<Type> {
    let written = written.trim();
    if let Some(inner) = written.strip_suffix('?') {
        return read_type(inner).map(Type::optional);
    }
    if let Some(inner) = written.strip_prefix('[').and_then(|r| r.strip_suffix(']')) {
        return read_type(inner).map(Type::list);
    }
    Some(match written {
        "text" | "String" => Type::Text,
        "whole" | "Int" => Type::Int,
        "number" | "Double" => Type::Number,
        "bool" | "Bool" | "Boolean" => Type::Bool,
        "" => return None,
        // Anything else is a model the application owns, passed through untouched, which is the
        // same rule a component's own signature follows.
        other if other.starts_with(|first: char| first.is_uppercase()) => Type::Model {
            name: other.to_owned(),
            module: String::new(),
        },
        _ => return None,
    })
}

fn unknown_type(path: &Path, text: &str, name: &str, field: &str, written: &str) -> Diagnostic {
    Diagnostic::error(Code::CapabilityInvalid)
        .message(format!("`{written}` is not a type Weft writes"))
        .at(path, key_span(text, name), "declared here")
        .help(format!(
            "`{field}` takes `text`, `whole`, `number`, `bool`, a model the application owns, or \
             any of those with `[]` around it or `?` after it"
        ))
}

/// Where a `[Name]` heading sits in the file, so a diagnostic points at the declaration.
fn key_span(text: &str, name: &str) -> diag::Span {
    let heading = format!("[{name}]");
    text.find(&heading).map_or(diag::Span::ZERO, |at| {
        #[expect(
            clippy::cast_possible_truncation,
            reason = "a declaration file is far smaller than four gigabytes"
        )]
        diag::Span::new(at as u32, (at + heading.len()) as u32)
    })
}

fn span_of(text: &str, span: Option<std::ops::Range<usize>>) -> diag::Span {
    let Some(span) = span else {
        return diag::Span::ZERO;
    };
    let _ = text;
    #[expect(
        clippy::cast_possible_truncation,
        reason = "a declaration file is far smaller than four gigabytes"
    )]
    diag::Span::new(span.start as u32, span.end as u32)
}
