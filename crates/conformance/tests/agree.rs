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

/// Every primitive the dialect draws, and everything a component can tell assistive technology,
/// is exercised by at least one component here. A field nothing draws is a field no reader, no
/// author and no emitter is held to: the three could disagree about it and this suite would say
/// they agree, because nothing ever asks.
#[test]
fn nothing_the_dialect_draws_goes_unpinned() {
    let registry = registry::build();
    let mut drawn: std::collections::BTreeSet<&'static str> = std::collections::BTreeSet::new();
    let mut told: std::collections::BTreeSet<&'static str> = std::collections::BTreeSet::new();
    for (directory, name) in components() {
        let suite = Suite::load(&directory, &name, &registry)
            .unwrap_or_else(|error| panic!("{name}: {error}"));
        let read = suite
            .read(&registry)
            .unwrap_or_else(|error| panic!("{name}: {error}"));
        for component in &read {
            component.body.visit(&mut |node| {
                let ir::Node::Element { element } = node else {
                    return;
                };
                if let Some(primitive) = element.kind.primitive() {
                    drawn.insert(primitive.name());
                }
                let a11y = &element.a11y;
                for (said, set) in [
                    ("a11y-label", a11y.label.is_some()),
                    ("a11y-hint", a11y.hint.is_some()),
                    ("a11y-value", a11y.value.is_some()),
                    ("a11y-hidden", a11y.hidden),
                    ("a11y-merge", a11y.merge_children),
                    ("a11y-heading", a11y.heading),
                    ("a11y-selected", a11y.selected.is_some()),
                    ("a11y-order", a11y.order.is_some()),
                ] {
                    if set {
                        told.insert(said);
                    }
                }
            });
        }
    }
    let missing: Vec<&str> = ir::Primitive::ALL
        .into_iter()
        .map(ir::Primitive::name)
        .filter(|name| !drawn.contains(name))
        .collect();
    assert!(
        missing.is_empty(),
        "no component here draws {}; write one, or the three languages are free to disagree",
        missing.join(", ")
    );
    let unsaid: Vec<&str> = [
        "a11y-label",
        "a11y-hint",
        "a11y-value",
        "a11y-hidden",
        "a11y-merge",
        "a11y-heading",
        "a11y-selected",
        "a11y-order",
    ]
    .into_iter()
    .filter(|said| !told.contains(said))
    .collect();
    assert!(
        unsaid.is_empty(),
        "no component here says {}; write one, or the three languages are free to disagree",
        unsaid.join(", ")
    );
}

/// Write each language's normalised IR to the scratch directory, to compare whole.
#[test]
#[ignore = "a reading aid, not a check"]
fn dump() {
    // Every component, not a list that goes stale the moment one is added.
    for (directory, component) in components() {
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
