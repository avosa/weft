//! The readers and emitters this build carries.
//!
//! Adding a target or a language means registering one more here, and nothing else in the
//! compiler changes. `weft targets` prints what this function returned.

use plugin::{Reader, Registry};

/// Every reader and emitter compiled into this binary.
pub fn build() -> Registry {
    let mut registry = Registry::new();
    registry.add_reader(Box::new(VueReader));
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn this_build_reads_vue() {
        let registry = build();
        assert!(registry.reader_for("Card.ui.vue").is_some());
        assert_eq!(registry.languages().len(), 1);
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
    fn a_file_no_reader_claims_is_left_alone() {
        assert!(build().reader_for("Card.swift").is_none());
    }
}
