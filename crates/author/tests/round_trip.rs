//! Authoring a component and reading the result has to produce the IR it started from.
//!
//! That property is what makes `weft import` safe: nothing is lost on the way out and back.

use std::path::{Path, PathBuf};

use ir::{Component, Language};

/// The conformance fixtures, which are the components written the way a person writes them.
fn fixtures() -> Vec<(String, PathBuf)> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(Path::parent)
        .expect("the repository root")
        .join("conformance");
    let mut found = Vec::new();
    for entry in std::fs::read_dir(&root).expect("the fixtures") {
        let directory = entry.expect("an entry").path();
        if !directory.is_dir() {
            continue;
        }
        for file in std::fs::read_dir(&directory).expect("a fixture") {
            let path = file.expect("a file").path();
            let name = path
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or_default();
            if let Some(component) = name.strip_suffix(".ui.vue") {
                found.push((component.to_owned(), directory.clone()));
            }
        }
    }
    found.sort();
    found
}

/// Read one source with the reader its language names.
fn read(path: &Path, text: &str, language: &str) -> Component {
    let mut report = diag::Report::new();
    let component = match language {
        "vue" => read_vue::read(path, text, &mut report),
        "swift" => read_swift::read(path, text, &mut report),
        "compose" => read_compose::read(path, text, &mut report),
        other => panic!("nothing reads {other}"),
    };
    assert!(
        !report.has_errors(),
        "{}\n{text}",
        report.render(diag::Color::Never, false)
    );
    component.expect("a component")
}

/// Everything that does not survive a round trip by design: spans, and where it came from.
fn stripped(component: &Component) -> String {
    let mut json: serde_json::Value = serde_json::to_value(component).expect("the IR serialises");
    strip(&mut json);
    serde_json::to_string_pretty(&json).expect("the IR serialises")
}

/// Remove every span, and the fields that name the file rather than describe the component.
fn strip(value: &mut serde_json::Value) {
    match value {
        serde_json::Value::Object(map) => {
            map.remove("span");
            map.remove("source");
            map.remove("language");
            for (_, inner) in map.iter_mut() {
                strip(inner);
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

/// One language name, for narrowing a run while a writer is being built.
fn leak(name: String) -> &'static str {
    Box::leak(name.into_boxed_str())
}

#[test]
fn every_fixture_survives_being_written_back_out() {
    for (name, directory) in fixtures() {
        for language in std::env::var("ROUND_TRIP_ONLY")
            .ok()
            .map_or_else(|| author::LANGUAGES.to_vec(), |only| vec![leak(only)])
        {
            let extension = author::extension(&Language::known(language)).expect("a language");
            let path = directory.join(format!("{name}.{extension}"));
            let source = std::fs::read_to_string(&path).expect("a fixture");
            let component = read(&path, &source, language);

            let written = author::write(&component, &Language::known(language)).expect("written");
            let again = read(&path, &written, language);

            assert_eq!(
                stripped(&component),
                stripped(&again),
                "{name} in {language} changed when it was written back out:\n{written}"
            );
        }
    }
}

#[test]
fn a_component_written_in_another_language_says_the_same_thing() {
    for (name, directory) in fixtures() {
        let from = Language::known(Language::VUE);
        let path = directory.join(format!("{name}.ui.vue"));
        let source = std::fs::read_to_string(&path).expect("a fixture");
        let component = read(&path, &source, from.as_str());

        for language in [Language::SWIFT, Language::COMPOSE] {
            let language = Language::known(language);
            let written = author::write(&component, &language).expect("written");
            let extension = author::extension(&language).expect("a language");
            let path = directory.join(format!("{name}.{extension}"));
            let again = read(&path, &written, language.as_str());

            assert_eq!(
                conformance::normalised(&component),
                conformance::normalised(&again),
                "{name} says something different in {language}:\n{written}"
            );
        }
    }
}
