//! One component in three languages has to produce the same IR.
//!
//! This is the check that makes the three readers interchangeable rather than merely similar. A
//! reader that drifts fails here before anybody notices a difference in an app.
//!
//! Spans differ, because the same component is written in three files of different lengths, so
//! they are cleared before the comparison. Everything else has to match exactly.

use std::path::Path;

use diag::{Color, Report};
use ir::{Component, Language};

/// One component, written in every language a build can read.
#[derive(Debug, Clone)]
pub struct Trio {
    /// What the component is called.
    pub name: String,
    /// The Vue source.
    pub vue: String,
    /// The `SwiftUI` source.
    pub swift: String,
    /// The Compose source.
    pub compose: String,
}

impl Trio {
    /// Read a directory holding `<name>.ui.vue`, `<name>.ui.swift` and `<name>.ui.kt`.
    pub fn load(directory: &Path, name: &str) -> std::io::Result<Self> {
        Ok(Self {
            name: name.to_owned(),
            vue: std::fs::read_to_string(directory.join(format!("{name}.ui.vue")))?,
            swift: std::fs::read_to_string(directory.join(format!("{name}.ui.swift")))?,
            compose: std::fs::read_to_string(directory.join(format!("{name}.ui.kt")))?,
        })
    }

    /// Read every language, reporting whatever any reader reported.
    pub fn read(&self) -> Result<[Component; 3], String> {
        let vue = read_one(
            &format!("{}.ui.vue", self.name),
            &self.vue,
            &Language::known(Language::VUE),
        )?;
        let swift = read_one(
            &format!("{}.ui.swift", self.name),
            &self.swift,
            &Language::known(Language::SWIFT),
        )?;
        let compose = read_one(
            &format!("{}.ui.kt", self.name),
            &self.compose,
            &Language::known(Language::COMPOSE),
        )?;
        Ok([vue, swift, compose])
    }

    /// Whether all three produce the same IR, and what differs when they do not.
    pub fn agree(&self) -> Result<(), String> {
        let [vue, swift, compose] = self.read()?;
        let vue_json = normalised(&vue);
        for other in [&swift, &compose] {
            let other_json = normalised(other);
            if other_json != vue_json {
                return Err(difference(&vue_json, &other_json, other.language.as_str()));
            }
        }
        Ok(())
    }
}

/// Read one source with the reader its language names.
fn read_one(name: &str, text: &str, language: &Language) -> Result<Component, String> {
    let path = std::path::PathBuf::from(name);
    let mut report = Report::new();
    let component = match language.as_str() {
        "vue" => read_vue::read(&path, text, &mut report),
        "swift" => read_swift::read(&path, text, &mut report),
        "compose" => read_compose::read(&path, text, &mut report),
        other => return Err(format!("nothing reads {other}")),
    };
    match component {
        Some(component) if !report.has_errors() => Ok(component),
        _ => Err(format!(
            "the {language} reader reported:\n{}",
            report.render(Color::Never, false)
        )),
    }
}

/// A component as JSON, with everything that is allowed to differ removed.
///
/// The language, the source file and every span differ by construction; the view tree, the
/// signature and the state must not.
pub fn normalised(component: &Component) -> String {
    let mut value = serde_json::to_value(component).unwrap_or(serde_json::Value::Null);
    strip(&mut value);
    if let Some(object) = value.as_object_mut() {
        object.remove("language");
        object.remove("source");
        // A model's module is written in Vue and absent in the other two, which name the type
        // only; the type's own name is what has to agree.
        object.remove("imports");
    }
    serde_json::to_string_pretty(&value).unwrap_or_default()
}

/// Remove every span and every module, and sort what has no order, however deep.
///
/// The order of an element's attributes carries no meaning in the IR: each emitter writes them in
/// the order its own platform needs, so a reader that finds them in a different order has still
/// read the same component.
fn strip(value: &mut serde_json::Value) {
    match value {
        serde_json::Value::Object(object) => {
            object.remove("span");
            object.remove("module");
            for (key, child) in object.iter_mut() {
                strip(child);
                if matches!(key.as_str(), "attributes" | "handlers")
                    && let Some(items) = child.as_array_mut()
                {
                    items.sort_by_key(|item| {
                        item.get("name")
                            .or_else(|| item.get("event"))
                            .and_then(|name| name.as_str())
                            .unwrap_or_default()
                            .to_owned()
                    });
                }
            }
        }
        serde_json::Value::Array(items) => {
            for item in items {
                strip(item);
            }
        }
        _ => {}
    }
}

/// The first line that differs, with a little either side.
fn difference(left: &str, right: &str, language: &str) -> String {
    let left_lines: Vec<&str> = left.lines().collect();
    let right_lines: Vec<&str> = right.lines().collect();
    for (i, (a, b)) in left_lines.iter().zip(&right_lines).enumerate() {
        if a != b {
            let from = i.saturating_sub(3);
            let context: Vec<String> = left_lines[from..i]
                .iter()
                .map(|line| format!("  {line}"))
                .collect();
            return format!(
                "vue and {language} disagree at line {}:\n{}\n  vue      {a}\n  {language} {b}",
                i + 1,
                context.join("\n")
            );
        }
    }
    format!(
        "vue has {} lines and {language} has {}",
        left_lines.len(),
        right_lines.len()
    )
}
