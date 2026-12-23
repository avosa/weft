//! The IR's versioned envelope, and the migrations that carry an older document forward.
//!
//! Every generated file and every written IR document names the Weft release and IR version
//! that produced it. Weft migrates forward, never backward: a document from a newer Weft asks
//! for a newer Weft.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use weft_diag::{Code, Diagnostic, Span};

use crate::component::Component;

/// The IR schema version this Weft release reads and writes.
pub const IR_VERSION: u32 = 1;

/// A component with the envelope that says how to read it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Document {
    /// The schema version the body is written in.
    pub ir_version: u32,
    /// The Weft release that wrote it.
    pub weft: String,
    /// The component.
    pub component: Component,
}

impl Document {
    /// Wrap `component` for this Weft release.
    pub fn new(weft: impl Into<String>, component: Component) -> Self {
        Self {
            ir_version: IR_VERSION,
            weft: weft.into(),
            component,
        }
    }

    /// The document as pretty JSON, which is what `weft build --ir` writes.
    pub fn to_json(&self) -> String {
        serde_json::to_string_pretty(self).unwrap_or_default()
    }
}

/// One step forward between two schema versions.
#[derive(Clone, Copy)]
pub struct Migration {
    /// The version this step reads.
    pub from: u32,
    /// The version this step writes.
    pub to: u32,
    /// The change, applied in place.
    pub apply: fn(&mut Value),
}

/// Every migration this release ships, in order.
///
/// The IR is at its first version, so there is nothing to carry forward yet. A new version adds
/// one row, and [`read`] applies the chain automatically.
pub static MIGRATIONS: &[Migration] = &[];

/// Read a document, migrating it forward if it was written by an older Weft.
pub fn read(text: &str, path: &std::path::Path) -> Result<Document, Diagnostic> {
    let mut value: Value = serde_json::from_str(text).map_err(|error| {
        Diagnostic::error(Code::IrVersionUnsupported)
            .message(format!("this is not a Weft IR document: {error}"))
            .at(path, Span::ZERO, "here")
    })?;

    let found = value
        .get("ir_version")
        .and_then(Value::as_u64)
        .and_then(|v| u32::try_from(v).ok())
        .ok_or_else(|| {
            Diagnostic::error(Code::IrVersionUnsupported)
                .message("this document does not say which IR version it is")
                .at(path, Span::ZERO, "here")
                .help("regenerate it from its source with `weft build`")
        })?;

    migrate_with(MIGRATIONS, &mut value, found, IR_VERSION)
        .map_err(|error| error.at(path, Span::ZERO, "here"))?;

    serde_json::from_value(value).map_err(|error| {
        Diagnostic::error(Code::IrVersionUnsupported)
            .message(format!("this Weft IR document could not be read: {error}"))
            .at(path, Span::ZERO, "here")
            .help("regenerate it from its source with `weft build`")
    })
}

/// Apply a chain of migrations to carry `value` from `found` up to `target`.
///
/// Kept separate from the table so the chain itself is tested, whatever the table holds.
pub fn migrate_with(
    table: &[Migration],
    value: &mut Value,
    found: u32,
    target: u32,
) -> Result<(), Diagnostic> {
    if found == target {
        return Ok(());
    }
    if found > target {
        return Err(Diagnostic::error(Code::IrVersionUnsupported)
            .message(format!(
                "this document is Weft IR {found}, and this Weft reads up to {target}"
            ))
            .help("upgrade Weft, or regenerate the file from its source"));
    }

    let mut current = found;
    while current < target {
        let Some(step) = table.iter().find(|m| m.from == current) else {
            return Err(Diagnostic::error(Code::IrVersionUnsupported)
                .message(format!(
                    "this Weft release has no migration from Weft IR {current} to {target}"
                ))
                .help("regenerate the file from its source with `weft build`"));
        };
        (step.apply)(value);
        if let Some(object) = value.as_object_mut() {
            object.insert("ir_version".to_owned(), Value::from(step.to));
        }
        current = step.to;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::*;
    use crate::component::{Component, Language};
    use crate::node::{Element, Node, Primitive};

    fn document() -> Document {
        Document::new(
            "0.0.0",
            Component {
                name: "Empty".into(),
                language: Language::known(Language::VUE),
                source: "weft/components/Empty.ui.vue".into(),
                doc: None,
                imports: Vec::new(),
                props: Vec::new(),
                events: Vec::new(),
                state: Vec::new(),
                computed: Vec::new(),
                body: Node::element(Element::primitive(Primitive::VStack, Span::ZERO)),
                fixed_layout: false,
            },
        )
    }

    #[test]
    fn round_trips_at_the_current_version() {
        let text = document().to_json();
        let back = read(&text, Path::new("Empty.ir.json")).unwrap();
        assert_eq!(back, document());
        assert_eq!(back.ir_version, IR_VERSION);
    }

    #[test]
    fn refuses_a_document_from_a_newer_weft() {
        let mut text = document();
        text.ir_version = IR_VERSION + 1;
        let error = read(&text.to_json(), Path::new("Empty.ir.json")).unwrap_err();
        assert_eq!(error.code, Code::IrVersionUnsupported);
        assert!(error.message.contains("reads up to"), "{}", error.message);
    }

    #[test]
    fn refuses_a_document_with_no_version_at_all() {
        let error = read("{\"component\":{}}", Path::new("Empty.ir.json")).unwrap_err();
        assert!(
            error.message.contains("which IR version"),
            "{}",
            error.message
        );
    }

    #[test]
    fn carries_a_document_forward_through_every_step() {
        fn rename(value: &mut Value) {
            if let Some(object) = value.as_object_mut()
                && let Some(name) = object.remove("old_name")
            {
                object.insert("name".to_owned(), name);
            }
        }
        fn add_flag(value: &mut Value) {
            if let Some(object) = value.as_object_mut() {
                object.insert("fixed_layout".to_owned(), Value::Bool(false));
            }
        }
        let table = [
            Migration {
                from: 1,
                to: 2,
                apply: rename,
            },
            Migration {
                from: 2,
                to: 3,
                apply: add_flag,
            },
        ];
        let mut value = serde_json::json!({ "ir_version": 1, "old_name": "PostCard" });
        migrate_with(&table, &mut value, 1, 3).unwrap();
        assert_eq!(value["ir_version"], 3);
        assert_eq!(value["name"], "PostCard");
        assert_eq!(value["fixed_layout"], false);
        assert!(value.get("old_name").is_none());
    }

    #[test]
    fn a_gap_in_the_chain_is_reported_rather_than_skipped() {
        fn noop(_: &mut Value) {}
        let table = [Migration {
            from: 1,
            to: 2,
            apply: noop,
        }];
        let mut value = serde_json::json!({ "ir_version": 1 });
        let error = migrate_with(&table, &mut value, 1, 4).unwrap_err();
        assert!(
            error.message.contains("no migration from Weft IR 2"),
            "{}",
            error.message
        );
    }

    #[test]
    fn migrating_to_the_same_version_changes_nothing() {
        let mut value = serde_json::json!({ "ir_version": 1, "name": "PostCard" });
        let before = value.clone();
        migrate_with(MIGRATIONS, &mut value, 1, 1).unwrap();
        assert_eq!(value, before);
    }
}
