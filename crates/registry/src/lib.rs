//! The readers, writers and emitters a build carries.
//!
//! Adding a target or a language means registering one more here, and nothing else in the
//! compiler changes. Every surface asks for the same set: the command line, the language server
//! and the `WebAssembly` build all read whatever this returns, so none of them can drift from
//! the others on what Weft understands.

use plugin::{Reader, Registry, Writer};

/// Every reader, writer and emitter compiled into this binary.
pub fn build() -> Registry {
    let mut registry = Registry::new();
    registry.add_reader(Box::new(VueReader));
    #[cfg(feature = "tree-sitter-readers")]
    {
        registry.add_reader(Box::new(SwiftReader));
        registry.add_reader(Box::new(ComposeReader));
    }
    for language in [
        ir::Language::VUE,
        ir::Language::SWIFT,
        ir::Language::COMPOSE,
    ] {
        registry.add_writer(Box::new(SourceWriter {
            language: ir::Language::known(language),
        }));
    }
    registry.add_emitter(Box::new(emit_swiftui::SwiftUi));
    registry.add_emitter(Box::new(emit_compose::Compose));
    registry.add_emitter(Box::new(emit_vue::Vue::html()));
    registry
}

/// Every reader, writer and emitter, with the targets a project declares in its own vocabulary.
///
/// A project that draws with its own primitive components rather than a framework's elements says
/// so in its config; the same emitter then writes a second target in those words. Weft arranges,
/// and what the arrangement is drawn with is the app's.
#[must_use]
pub fn build_for(config: &config::Config) -> Registry {
    let mut registry = build();
    for (target, vocabulary) in &config.vocabulary {
        let Ok(named) = target.parse::<ir::Target>() else {
            continue;
        };
        if vocabulary.emitter == ir::Target::WEB {
            registry.add_emitter(Box::new(emit_vue::Vue::speaking(emit_vue::Words {
                target: named,
                from: vocabulary.from.clone(),
                words: vocabulary.words.clone(),
            })));
        }
    }
    registry
}

/// One of Weft's own writers, behind the trait every writer implements.
///
/// The three share one implementation because they share one shape: the language says which
/// dialect the same tree is written in. An outside language registers its own.
struct SourceWriter {
    language: ir::Language,
}

impl Writer for SourceWriter {
    fn language(&self) -> ir::Language {
        self.language.clone()
    }

    fn extension(&self) -> &str {
        author::extension(&self.language).unwrap_or("ui.txt")
    }

    fn write(&self, component: &ir::Component) -> String {
        author::write(component, &self.language).unwrap_or_default()
    }
}

/// Everything this build's emitters say, as the core holds it.
pub fn defaults() -> config::Defaults {
    let registry = build();
    let mut output = std::collections::BTreeMap::new();
    for target in registry.targets() {
        let under = registry
            .emitter(&target)
            .map(plugin::Emitter::output_under)
            .unwrap_or_default();
        if !under.is_empty() {
            output.insert(
                target.as_str().to_owned(),
                std::path::PathBuf::from(default_root(target.as_str())).join(under),
            );
        }
    }
    config::Defaults {
        toolchains: toolchains(),
        output,
    }
}

/// The directory a target's own build file sits in when a project never said.
///
/// `weft init` reads it from the build file it found; this is the fallback for a project whose
/// configuration names a target and places it nowhere.
fn default_root(target: &str) -> &'static str {
    match target {
        "ios" => "ios",
        "android" => "android",
        "web" => "web",
        _ => "generated",
    }
}

/// Every toolchain this build's emitters generate against, as the core holds them.
pub fn toolchains() -> config::Toolchains {
    let mut out = config::Toolchains::new();
    for (key, toolchain) in build().toolchains() {
        out.declare(
            key,
            toolchain.oldest,
            toolchain.newest,
            toolchain.found_in,
            detector(key),
            toolchain.default_to,
        );
    }
    out
}

/// How a toolchain's version is read from a project when it says `auto`.
///
/// The emitter says which place to look by naming its key; the reading itself is generic, so a
/// target whose version lives in a Gradle catalog or a package file needs no code of its own.
fn detector(key: &str) -> fn(&std::path::Path) -> Option<config::Version> {
    match key {
        "swift" => config::detect_swift,
        "kotlin" => |root| config::detect_catalog(root, "kotlin"),
        "compose_bom" => |root| config::detect_catalog(root, "composeBom"),
        "vue" => |root| config::detect_package(root, "vue"),
        "typescript" => |root| config::detect_package(root, "typescript"),
        "vite" => |root| config::detect_package(root, "vite"),
        _ => config::Toolchains::undetected,
    }
}

/// The Vue reader, behind the trait every reader implements.
struct VueReader;

impl Reader for VueReader {
    fn language(&self) -> ir::Language {
        ir::Language::known(ir::Language::VUE)
    }

    fn extensions(&self) -> &[&str] {
        &["ui.vue"]
    }

    fn read(
        &self,
        path: &std::path::Path,
        text: &str,
        report: &mut diag::Report,
    ) -> Option<ir::Component> {
        read_vue::read(path, text, report)
    }
}

/// The `SwiftUI` reader, behind the trait every reader implements.
#[cfg(feature = "tree-sitter-readers")]
struct SwiftReader;

#[cfg(feature = "tree-sitter-readers")]
impl Reader for SwiftReader {
    fn language(&self) -> ir::Language {
        ir::Language::known(ir::Language::SWIFT)
    }

    fn extensions(&self) -> &[&str] {
        &["ui.swift"]
    }

    fn read(
        &self,
        path: &std::path::Path,
        text: &str,
        report: &mut diag::Report,
    ) -> Option<ir::Component> {
        read_swift::read(path, text, report)
    }
}

/// The Compose reader, behind the same trait.
#[cfg(feature = "tree-sitter-readers")]
struct ComposeReader;

#[cfg(feature = "tree-sitter-readers")]
impl Reader for ComposeReader {
    fn language(&self) -> ir::Language {
        ir::Language::known(ir::Language::COMPOSE)
    }

    fn extensions(&self) -> &[&str] {
        &["ui.kt"]
    }

    fn read(
        &self,
        path: &std::path::Path,
        text: &str,
        report: &mut diag::Report,
    ) -> Option<ir::Component> {
        read_compose::read(path, text, report)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn this_build_reads_vue() {
        let registry = build();
        assert!(registry.reader_for("Card.ui.vue").is_some());
        assert_eq!(
            registry
                .reader_for("Card.ui.vue")
                .map(|reader| reader.language().to_string()),
            Some("vue".to_owned())
        );
    }

    #[test]
    fn this_build_writes_swiftui() {
        let registry = build();
        let ios = registry.emitter(&ir::Target::known(ir::Target::IOS));
        assert_eq!(ios.map(plugin::Emitter::extension), Some("swift"));
    }

    #[test]
    fn this_build_writes_compose() {
        let registry = build();
        let android = registry.emitter(&ir::Target::known(ir::Target::ANDROID));
        assert_eq!(android.map(plugin::Emitter::extension), Some("kt"));
    }

    #[test]
    fn this_build_writes_vue() {
        let registry = build();
        let web = registry.emitter(&ir::Target::known(ir::Target::WEB));
        assert_eq!(web.map(plugin::Emitter::extension), Some("vue"));
    }

    #[test]
    fn this_build_reads_all_three_languages() {
        let registry = build();
        assert_eq!(registry.languages().len(), 3);
        assert_eq!(
            registry
                .reader_for("Card.ui.swift")
                .map(|r| r.language().to_string()),
            Some("swift".to_owned())
        );
        assert_eq!(
            registry
                .reader_for("Card.ui.kt")
                .map(|r| r.language().to_string()),
            Some("compose".to_owned())
        );
    }

    #[test]
    fn a_file_no_reader_claims_is_left_alone() {
        assert!(build().reader_for("Card.txt").is_none());
    }

    /// The compatibility policy, asserted against what the emitters themselves declare: each
    /// release supports the current stable and the previous major.
    #[test]
    fn todays_stable_toolchains_are_accepted() {
        let toolchains = toolchains();
        for (key, version) in [
            ("swift", "6.3.3"),
            ("kotlin", "2.5.0"),
            ("vue", "3.5"),
            ("vue", "3.6.0-rc.1"),
            ("typescript", "7.0"),
            ("vite", "8.1"),
            ("ios_min", "17"),
            ("android_min_sdk", "26"),
        ] {
            assert!(
                toolchains.accepts(key, &version.parse().expect("a version")),
                "{key} {version} is not accepted"
            );
        }
    }

    #[test]
    fn a_version_from_the_future_is_rejected() {
        let toolchains = toolchains();
        assert!(!toolchains.accepts("swift", &"7.0".parse().expect("a version")));
        assert!(!toolchains.accepts("kotlin", &"3.0".parse().expect("a version")));
    }

    #[test]
    fn every_declared_toolchain_has_a_key_and_a_range_the_right_way_round() {
        let registry = build();
        let declared = registry.toolchains();
        assert!(!declared.is_empty(), "no emitter declares a toolchain");
        for (key, toolchain) in &declared {
            assert!(!key.is_empty(), "a toolchain with no key");
            assert!(!toolchain.found_in.is_empty(), "{key} says nothing");
            let range = config::Toolchains::range(toolchain.oldest, toolchain.newest);
            assert!(range, "{key} range is inverted");
        }
    }

    #[test]
    fn every_target_that_can_be_written_can_also_be_read_back() {
        let registry = build();
        for target in registry.targets() {
            assert!(
                registry.emitter(&target).is_some(),
                "{target} is listed and has no emitter"
            );
        }
        for language in registry.languages() {
            assert!(
                registry.writer(&language).is_some(),
                "{language} is read and cannot be written back out"
            );
        }
    }
}
