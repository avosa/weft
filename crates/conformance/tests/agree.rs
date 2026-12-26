//! Every component in `conformance/` has to read the same in all three languages.

use std::path::{Path, PathBuf};

use conformance::Suite;

/// The directory holding the components, found from this crate.
fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../conformance")
}

/// Every component directory, in a stable order.
fn components() -> Vec<(PathBuf, String)> {
    let mut found = Vec::new();
    let Ok(entries) = std::fs::read_dir(root()) else {
        return found;
    };
    let mut directories: Vec<PathBuf> = entries
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|p| p.is_dir())
        .collect();
    directories.sort();
    for directory in directories {
        let Ok(files) = std::fs::read_dir(&directory) else {
            continue;
        };
        let mut names: Vec<String> = files
            .filter_map(Result::ok)
            .filter_map(|entry| {
                entry
                    .file_name()
                    .to_str()
                    .and_then(|name| name.strip_suffix(".ui.vue").map(ToOwned::to_owned))
            })
            .collect();
        names.sort();
        for name in names {
            found.push((directory.clone(), name));
        }
    }
    found
}

#[test]
fn there_is_something_to_check() {
    assert!(
        !components().is_empty(),
        "no conformance components in {}",
        root().display()
    );
}

#[test]
fn every_component_reads_the_same_in_every_language() {
    let registry = registry::build();
    for (directory, name) in components() {
        let suite = Suite::load(&directory, &name, &registry)
            .unwrap_or_else(|error| panic!("{name}: {error}"));
        assert!(
            suite.sources.len() > 1,
            "{name} is written in one language only, so nothing is being compared"
        );
        if let Err(difference) = suite.agree(&registry) {
            panic!("{name}:\n{difference}");
        }
    }
}

/// Write each language's normalised IR to the scratch directory, to compare whole.
#[test]
#[ignore = "a reading aid, not a check"]
fn dump() {
    for name in ["greeting", "list"] {
        let directory = root().join(name);
        let component = std::fs::read_dir(&directory)
            .unwrap()
            .filter_map(Result::ok)
            .find_map(|entry| {
                entry
                    .file_name()
                    .to_str()
                    .and_then(|file| file.strip_suffix(".ui.vue"))
                    .map(ToOwned::to_owned)
            })
            .unwrap();
        let registry = registry::build();
        let suite = conformance::Suite::load(&directory, &component, &registry).unwrap();
        for one in &suite.read(&registry).unwrap() {
            let path =
                std::env::temp_dir().join(format!("{component}.{}.json", one.language.as_str()));
            std::fs::write(&path, conformance::normalised(one)).unwrap();
            println!("{}", path.display());
        }
    }
}
