//! One component, written in every language a build reads, has to produce the same IR.
//!
//! This is the check that makes the readers interchangeable rather than merely similar. A reader
//! that drifts fails here before anybody notices a difference in an app, and a language added
//! from outside is held to the same standard by registering a reader and dropping its sources in
//! beside the others.
//!
//! Spans differ, because the same component is written in files of different lengths, so they are
//! cleared before the comparison. Everything else has to match exactly.

use std::collections::BTreeMap;
use std::path::Path;

use diag::{Color, Report};
use ir::{Component, Language};
use plugin::Registry;

/// One component, written in every language a build can read.
#[derive(Debug, Clone)]
pub struct Suite {
    /// What the component is called.
    pub name: String,
    /// The source in each language, by the file it was read from.
    pub sources: BTreeMap<Language, (String, String)>,
}

impl Suite {
    /// Read a directory holding one `<name>.<extension>` per language the registry reads.
    ///
    /// A language with no source in the directory is not part of this component's suite; the
    /// check is that the languages that are there agree.
    ///
    /// # Errors
    ///
    /// Returns the first read error, naming the file.
    pub fn load(directory: &Path, name: &str, registry: &Registry) -> std::io::Result<Self> {
        let mut sources = BTreeMap::new();
        for language in registry.languages() {
            let Some(reader) = registry.reader(&language) else {
                continue;
            };
            for extension in reader.extensions() {
                let file = format!("{name}.{extension}");
                let path = directory.join(&file);
                if !path.is_file() {
                    continue;
                }
                sources.insert(language.clone(), (file, std::fs::read_to_string(&path)?));
                break;
            }
        }
        Ok(Self {
            name: name.to_owned(),
            sources,
        })
    }

    /// Read every language, reporting whatever any reader reported.
    ///
    /// # Errors
    ///
    /// Returns what a reader reported, naming the language.
    pub fn read(&self, registry: &Registry) -> Result<Vec<Component>, String> {
        let mut out = Vec::with_capacity(self.sources.len());
        for (language, (file, text)) in &self.sources {
            out.push(read_one(file, text, language, registry)?);
        }
        Ok(out)
    }

    /// Whether every language produces the same IR, and what differs when one does not.
    ///
    /// # Errors
    ///
    /// Returns the difference, as a diff against the first language read.
    pub fn agree(&self, registry: &Registry) -> Result<(), String> {
        let components = self.read(registry)?;
        let Some((first, rest)) = components.split_first() else {
            return Ok(());
        };
        let expected = normalised(first);
        for other in rest {
            let found = normalised(other);
            if found != expected {
                return Err(difference(
                    &expected,
                    &found,
                    first.language.as_str(),
                    other.language.as_str(),
                ));
            }
        }
        Ok(())
    }
}

/// Read one source with the reader its language names.
fn read_one(
    name: &str,
    text: &str,
    language: &Language,
    registry: &Registry,
) -> Result<Component, String> {
    let path = std::path::PathBuf::from(name);
    let mut report = Report::new();
    let Some(reader) = registry.reader(language) else {
        return Err(format!("nothing in this build reads {language}"));
    };
    match reader.read(&path, text, &mut report) {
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
fn difference(left: &str, right: &str, first: &str, language: &str) -> String {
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
                "{first} and {language} disagree at line {}:\n{}\n  {first} {a}\n  {language} {b}",
                i + 1,
                context.join("\n")
            );
        }
    }
    format!(
        "{first} has {} lines and {language} has {}",
        left_lines.len(),
        right_lines.len()
    )
}
