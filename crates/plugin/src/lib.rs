//! The two plug-in points: a reader turns source into IR, an emitter turns IR into source.
//!
//! Weft's own readers and emitters implement these traits and nothing else, so a target or a
//! language added from outside is a first-class citizen by construction. A registry holds them
//! and is the only thing a build consults.

mod registry;

use std::path::{Path, PathBuf};

use config::Config;
use diag::{Diagnostic, Report};
use ir::{Component, Language, Target};
use pass::Adapters;
use tokens::TokenSet;

pub use registry::Registry;

/// Everything an emitter is given.
pub struct Context<'a> {
    /// The component to write.
    pub component: &'a Component,
    /// The project's configuration, including the target profile.
    pub config: &'a Config,
    /// Every token, resolved for every width class and appearance.
    pub tokens: &'a TokenSet,
    /// What each component name becomes on this target.
    pub adapters: &'a Adapters,
    /// Every other component the project holds, which this one may use.
    ///
    /// The whole component, not only its name: writing a call to one needs its signature, and a
    /// target that imports by file, as the web does, needs to know the name is Weft's own.
    pub siblings: &'a [Component],
    /// The Weft release doing the writing, for the generated file's header.
    pub weft_version: &'a str,
}

/// One file an emitter wrote.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Generated {
    /// Where it goes, relative to the target's output directory.
    pub path: PathBuf,
    /// What it holds.
    pub text: String,
}

impl Generated {
    /// A file at `path` holding `text`.
    pub fn new(path: impl Into<PathBuf>, text: impl Into<String>) -> Self {
        Self {
            path: path.into(),
            text: text.into(),
        }
    }
}

/// Turns one authoring language into the IR.
pub trait Reader: Send + Sync {
    /// The language this reader accepts.
    fn language(&self) -> Language;

    /// The file endings it recognises, longest first where they overlap.
    fn extensions(&self) -> &[&str];

    /// Read one file. Returns `None` when something stopped the read; the report says what.
    fn read(&self, path: &Path, text: &str, report: &mut Report) -> Option<Component>;

    /// Whether this reader handles a file name.
    fn handles(&self, name: &str) -> bool {
        self.extensions()
            .iter()
            .any(|extension| name.ends_with(extension))
    }
}

/// Turns the IR into source for one target.
pub trait Emitter: Send + Sync {
    /// The target this emitter writes for.
    fn target(&self) -> Target;

    /// The extension of the files it writes.
    fn extension(&self) -> &str;

    /// The smallest touch target the platform's guidelines ask for, in its own units.
    ///
    /// Weft pads an interactive element up to this unless its size is fixed below it.
    fn min_touch_target(&self) -> f32 {
        44.0
    }

    /// A line for `weft targets`, saying what this emitter produces.
    fn describe(&self) -> String {
        format!("{} source", self.target())
    }

    /// Write the files for one component.
    fn emit(&self, context: &Context<'_>) -> Result<Vec<Generated>, Vec<Diagnostic>>;

    /// Write the files a project needs once, such as the token definitions.
    ///
    /// Called once per build rather than once per component.
    fn emit_support(
        &self,
        context: &SupportContext<'_>,
    ) -> Result<Vec<Generated>, Vec<Diagnostic>> {
        let _ = context;
        Ok(Vec::new())
    }
}

/// Everything an emitter is given for the files a project needs once.
pub struct SupportContext<'a> {
    /// The project's configuration.
    pub config: &'a Config,
    /// Every token.
    pub tokens: &'a TokenSet,
    /// Every adapter.
    pub adapters: &'a Adapters,
    /// Every component in the project, so an emitter can write an index.
    pub components: &'a [Component],
    /// The Weft release doing the writing.
    pub weft_version: &'a str,
}
