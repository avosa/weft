//! The readers and emitters a build carries.
//!
//! Adding a target or a language means registering one more here, and nothing else in the
//! compiler changes. Every surface asks for the same set: the command line, the language server
//! and the `WebAssembly` build all read whatever this returns, so none of them can drift from
//! the others on what Weft understands.

use plugin::{Reader, Registry};

/// Every reader and emitter compiled into this binary.
pub fn build() -> Registry {
    let mut registry = Registry::new();
    registry.add_reader(Box::new(VueReader));
    #[cfg(feature = "tree-sitter-readers")]
    {
        registry.add_reader(Box::new(SwiftReader));
        registry.add_reader(Box::new(ComposeReader));
    }
    registry.add_emitter(Box::new(emit_swiftui::SwiftUi));
    registry.add_emitter(Box::new(emit_compose::Compose));
    registry.add_emitter(Box::new(emit_vue::Vue));
    registry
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
}
