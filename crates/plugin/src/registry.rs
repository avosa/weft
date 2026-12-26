//! The registry: every reader, writer and emitter a build can reach, looked up by identifier.

use std::collections::BTreeMap;

use diag::{Code, Diagnostic, Severity, Span};
use ir::{Language, Target};

use crate::{Emitter, Reader, Writer};

/// Every reader, writer and emitter available to a build.
#[derive(Default)]
pub struct Registry {
    readers: Vec<Box<dyn Reader>>,
    writers: Vec<Box<dyn Writer>>,
    emitters: BTreeMap<Target, Box<dyn Emitter>>,
}

impl Registry {
    /// An empty registry.
    pub fn new() -> Self {
        Self::default()
    }

    /// Add a reader. A second reader for the same language replaces the first.
    pub fn add_reader(&mut self, reader: Box<dyn Reader>) {
        let language = reader.language();
        self.readers
            .retain(|existing| existing.language() != language);
        self.readers.push(reader);
    }

    /// Add a writer. A second writer for the same language replaces the first.
    pub fn add_writer(&mut self, writer: Box<dyn Writer>) {
        let language = writer.language();
        self.writers
            .retain(|existing| existing.language() != language);
        self.writers.push(writer);
    }

    /// The writer for a language.
    pub fn writer(&self, language: &Language) -> Option<&dyn Writer> {
        self.writers
            .iter()
            .find(|writer| &writer.language() == language)
            .map(AsRef::as_ref)
    }

    /// Every language a component can be written back out in, in the order they were added.
    pub fn written_languages(&self) -> Vec<Language> {
        self.writers
            .iter()
            .map(|writer| writer.language())
            .collect()
    }

    /// Add an emitter. A second emitter for the same target replaces the first.
    pub fn add_emitter(&mut self, emitter: Box<dyn Emitter>) {
        self.emitters.insert(emitter.target(), emitter);
    }

    /// The reader for a file name, when one recognises it.
    pub fn reader_for(&self, name: &str) -> Option<&dyn Reader> {
        self.claiming(name).or_else(|| {
            // An application's own file is not named for Weft, so the plain extension decides:
            // `Card.swift` is read by whoever reads `.ui.swift`.
            let extension = name.rsplit_once('.')?.1;
            self.claiming(&format!("ui.{extension}"))
        })
    }

    /// The reader whose own extensions claim this name, if one does.
    fn claiming(&self, name: &str) -> Option<&dyn Reader> {
        self.readers
            .iter()
            .filter(|reader| reader.handles(name))
            // The longest matching extension wins, so `.ui.vue` beats a reader claiming `.vue`.
            .max_by_key(|reader| {
                reader
                    .extensions()
                    .iter()
                    .filter(|extension| name.ends_with(*extension))
                    .map(|extension| extension.len())
                    .max()
                    .unwrap_or(0)
            })
            .map(AsRef::as_ref)
    }

    /// The reader for a language.
    pub fn reader(&self, language: &Language) -> Option<&dyn Reader> {
        self.readers
            .iter()
            .find(|reader| &reader.language() == language)
            .map(AsRef::as_ref)
    }

    /// The emitter for a target.
    pub fn emitter(&self, target: &Target) -> Option<&dyn Emitter> {
        self.emitters.get(target).map(AsRef::as_ref)
    }

    /// Every language a component may be written in, in the order they were added.
    pub fn languages(&self) -> Vec<Language> {
        self.readers
            .iter()
            .map(|reader| reader.language())
            .collect()
    }

    /// Every target that can be generated for, in identifier order.
    pub fn targets(&self) -> Vec<Target> {
        self.emitters.keys().cloned().collect()
    }

    /// Every toolchain any registered emitter generates against, by its key in `[targets]`.
    ///
    /// Two emitters naming the same key is a project setting one version for both, which is what
    /// `swift` is for an iOS target and a macOS one.
    pub fn toolchains(&self) -> BTreeMap<&'static str, crate::Toolchain> {
        let mut out = BTreeMap::new();
        for emitter in self.emitters.values() {
            for toolchain in emitter.toolchains() {
                out.entry(toolchain.key)
                    .or_insert_with(|| toolchain.clone());
            }
        }
        out
    }

    /// Whether anything at all is registered.
    pub fn is_empty(&self) -> bool {
        self.readers.is_empty() && self.writers.is_empty() && self.emitters.is_empty()
    }

    /// Every target a project asks for that nothing in this build can write.
    pub fn missing_targets<'a>(&self, wanted: &'a [Target]) -> Vec<&'a Target> {
        wanted
            .iter()
            .filter(|target| self.emitter(target).is_none())
            .collect()
    }

    /// Say that a target cannot be written, at the severity the caller needs.
    ///
    /// A build cannot proceed without an emitter, and a check can, so the severity is the
    /// caller's to choose rather than this function's.
    pub fn no_emitter(
        &self,
        target: &Target,
        at: &std::path::Path,
        span: Span,
        severity: Severity,
    ) -> Diagnostic {
        let known: Vec<String> = self.targets().iter().map(ToString::to_string).collect();
        let base = match severity {
            Severity::Error => Diagnostic::error(Code::NoEmitterForTarget),
            Severity::Warning => Diagnostic::warning(Code::NoEmitterForTarget),
            Severity::Note => Diagnostic::note(Code::NoEmitterForTarget),
        };
        let diagnostic = base
            .message(format!("nothing in this build writes `{target}`"))
            .at(at, span, "asked for here");
        match diag::closest(target.as_str(), known.iter().map(String::as_str)) {
            Some(found) => diagnostic.help(format!("did you mean `{found}`?")),
            None if known.is_empty() => {
                diagnostic.help("this build carries no emitter at all; see docs/extending.md")
            }
            None => diagnostic.help(format!(
                "this build writes {}; an emitter for another target is a crate that registers \
                 one",
                known.join(", ")
            )),
        }
    }

    /// One diagnostic naming every target that cannot be written, rather than one each.
    pub fn no_emitter_for_all(
        &self,
        targets: &[&Target],
        at: &std::path::Path,
        span: Span,
        severity: Severity,
    ) -> Diagnostic {
        let named: Vec<String> = targets.iter().map(|target| format!("`{target}`")).collect();
        let known: Vec<String> = self.targets().iter().map(ToString::to_string).collect();
        let base = match severity {
            Severity::Error => Diagnostic::error(Code::NoEmitterForTarget),
            Severity::Warning => Diagnostic::warning(Code::NoEmitterForTarget),
            Severity::Note => Diagnostic::note(Code::NoEmitterForTarget),
        };
        let mut diagnostic =
            base.message(format!("nothing in this build writes {}", named.join(", ")));
        // A span of zero means the key was never written, so the file alone is the location.
        if span != Span::ZERO {
            diagnostic = diagnostic.at(at, span, "asked for here");
        }
        diagnostic.help(if known.is_empty() {
            "this build carries no emitter at all; see docs/extending.md".to_owned()
        } else {
            format!(
                "this build writes {}; an emitter for another target is a crate that registers \
                 one",
                known.join(", ")
            )
        })
    }

    /// Report every target a project asks for that nothing can write, as errors.
    pub fn missing(&self, wanted: &[Target], config_path: &std::path::Path) -> Vec<Diagnostic> {
        self.missing_targets(wanted)
            .into_iter()
            .map(|target| self.no_emitter(target, config_path, Span::ZERO, Severity::Error))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use diag::Report;
    use ir::Component;

    use super::*;
    use crate::{Context, Generated};

    struct Fake {
        target: &'static str,
        extension: &'static str,
    }

    impl Emitter for Fake {
        fn target(&self) -> Target {
            self.target.parse().expect("a valid identifier")
        }

        fn extension(&self) -> &str {
            self.extension
        }

        fn emit(&self, context: &Context<'_>) -> Result<Vec<Generated>, Vec<Diagnostic>> {
            Ok(vec![Generated::new(
                format!("{}.{}", context.component.name, self.extension),
                String::new(),
            )])
        }
    }

    struct FakeReader {
        language: &'static str,
        extensions: Vec<&'static str>,
    }

    impl Reader for FakeReader {
        fn language(&self) -> Language {
            self.language.parse().expect("a valid identifier")
        }

        fn extensions(&self) -> &[&str] {
            &self.extensions
        }

        fn read(&self, _path: &Path, _text: &str, _report: &mut Report) -> Option<Component> {
            None
        }
    }

    fn registry() -> Registry {
        let mut registry = Registry::new();
        registry.add_emitter(Box::new(Fake {
            target: "ios",
            extension: "swift",
        }));
        registry.add_emitter(Box::new(Fake {
            target: "harmonyos",
            extension: "ets",
        }));
        registry.add_reader(Box::new(FakeReader {
            language: "vue",
            extensions: vec!["ui.vue"],
        }));
        registry
    }

    #[test]
    fn finds_an_emitter_by_target() {
        let registry = registry();
        assert_eq!(registry.targets().len(), 2);
        assert_eq!(
            registry
                .emitter(&"harmonyos".parse().unwrap())
                .unwrap()
                .extension(),
            "ets"
        );
        assert!(registry.emitter(&"android".parse().unwrap()).is_none());
    }

    #[test]
    fn a_second_emitter_for_a_target_replaces_the_first() {
        let mut registry = registry();
        registry.add_emitter(Box::new(Fake {
            target: "ios",
            extension: "swiftui",
        }));
        assert_eq!(registry.targets().len(), 2);
        assert_eq!(
            registry
                .emitter(&"ios".parse().unwrap())
                .unwrap()
                .extension(),
            "swiftui"
        );
    }

    #[test]
    fn the_longest_matching_extension_wins() {
        let mut registry = registry();
        registry.add_reader(Box::new(FakeReader {
            language: "react",
            extensions: vec!["ui.tsx"],
        }));
        assert_eq!(
            registry
                .reader_for("Card.ui.vue")
                .unwrap()
                .language()
                .as_str(),
            "vue"
        );
        assert_eq!(
            registry
                .reader_for("Card.ui.tsx")
                .unwrap()
                .language()
                .as_str(),
            "react"
        );
        assert!(registry.reader_for("Card.swift").is_none());
    }

    #[test]
    fn a_target_nothing_writes_is_reported_with_what_is_available() {
        let registry = registry();
        let wanted: Vec<Target> = ["ios", "android"]
            .iter()
            .map(|id| id.parse::<Target>().unwrap())
            .collect();
        let missing = registry.missing(&wanted, Path::new("weft.config"));
        assert_eq!(missing.len(), 1);
        assert!(
            missing[0].message.contains("`android`"),
            "{:?}",
            missing[0].message
        );
        let help = missing[0].help.as_deref().unwrap();
        assert!(
            help.contains("harmonyos") || help.contains("did you mean"),
            "{help}"
        );
    }

    #[test]
    fn an_empty_registry_writes_nothing_and_says_so() {
        let registry = Registry::new();
        assert!(registry.is_empty());
        assert_eq!(registry.targets(), Vec::<Target>::new());
        assert_eq!(registry.languages(), Vec::<Language>::new());
    }

    #[test]
    fn languages_are_listed_in_the_order_they_were_added() {
        let registry = registry();
        assert_eq!(registry.languages().len(), 1);
        assert_eq!(registry.languages()[0].as_str(), "vue");
        assert!(registry.reader(&"vue".parse().unwrap()).is_some());
        assert!(registry.reader(&"svelte".parse().unwrap()).is_none());
    }
}
