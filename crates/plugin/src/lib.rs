//! The plug-in points: a reader turns source into IR, a writer turns IR back into the source a
//! person authors, an emitter turns IR into the source an application runs.
//!
//! Weft's own readers and emitters implement these traits and nothing else, so a target or a
//! language added from outside is a first-class citizen by construction. A registry holds them
//! and is the only thing a build consults.

mod registry;

use std::path::{Path, PathBuf};

use config::Config;
use diag::{Diagnostic, Report};
use ir::{Component, Language, Target};
use pass::{Adapters, Capabilities};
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

/// Turns the IR back into the source a person authors, in one language.
///
/// An emitter writes code for an application to run; a writer writes code for a person to edit.
/// The difference matters in every detail: a token is `color.ink` rather than a resolved value,
/// there is no header saying the file is generated, and nothing about previews or width plumbing
/// appears, because a reader puts none of that in the IR.
///
/// Every writer round-trips with the reader for its language: writing a component and reading the
/// result produces the IR it started from, which is what makes `weft import` safe and
/// `weft transfer` honest.
pub trait Writer: Send + Sync {
    /// The language this writer produces.
    fn language(&self) -> Language;

    /// The file ending a component of this language is written with, such as `ui.swift`.
    fn extension(&self) -> &str;

    /// Write one component as source a person would author.
    fn write(&self, component: &Component) -> String;
}

/// One toolchain an emitter generates against, and the range of it this release accepts.
///
/// Which versions of Swift, of Kotlin or of Vue a release supports is the emitter's knowledge,
/// not the compiler's: the core has no reason to have heard of any of them, and a target added
/// from outside states its own the same way.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Toolchain {
    /// The key it has in `[targets]`, such as `ios_min`.
    pub key: &'static str,
    /// The oldest version this release generates for.
    pub oldest: &'static str,
    /// The newest version this release generates for.
    pub newest: &'static str,
    /// Where the version is read from when the project says `auto`, for `weft doctor` to explain.
    pub found_in: &'static str,
    /// What the version is when a project says nothing, or empty for `auto`.
    ///
    /// The oldest release an emitter targets by default is the emitter's own choice: a project
    /// that never mentions iOS still has a deployment target, and the core has no view on it.
    pub default_to: &'static str,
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

    /// Where this target's build expects generated source, under the directory holding its own
    /// build file. Empty when the target has no convention of its own.
    fn output_under(&self) -> &'static str {
        ""
    }

    /// The toolchains this emitter generates against, with the range it supports for each.
    ///
    /// A target with nothing to pin returns nothing, which is what an emitter writing a format
    /// with no versioned toolchain behind it does.
    fn toolchains(&self) -> &[Toolchain] {
        &[]
    }

    /// A line for `weft targets`, saying what this emitter produces.
    fn describe(&self) -> String {
        format!("{} source", self.target())
    }

    /// Write the files for one component.
    fn emit(&self, context: &Context<'_>) -> Result<Vec<Generated>, Vec<Diagnostic>>;

    /// The manifest and layout a package of this target's generated source needs.
    ///
    /// A feature ships as the ecosystem's own package — a Swift package, a Gradle module, an npm
    /// package — so a team can take it without taking Weft. What that package looks like is the
    /// emitter's knowledge: only whoever writes Swift knows what a `Package.swift` says.
    ///
    /// The generated source is placed under `context.sources`; these are the files beside it.
    /// Returning nothing means this target has no package format of its own, and `weft pack`
    /// writes the source alone.
    fn packaged(&self, context: &PackageContext<'_>) -> Result<Vec<Generated>, Vec<Diagnostic>> {
        let _ = context;
        Ok(Vec::new())
    }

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

/// Everything an emitter is given to describe a package of its own output.
pub struct PackageContext<'a> {
    /// What the package is called, which is the project's name.
    pub name: &'a str,
    /// The version to publish it as.
    pub version: &'a str,
    /// The project's configuration.
    pub config: &'a Config,
    /// Every component the package carries, so a manifest can list them.
    pub components: &'a [Component],
    /// Where the generated source sits inside the package, such as `Sources/Weft`.
    pub sources: &'a str,
    /// The Weft release doing the packing.
    pub weft_version: &'a str,
}

/// Everything an emitter is given for the files a project needs once.
pub struct SupportContext<'a> {
    /// The project's configuration.
    pub config: &'a Config,
    /// Every token.
    pub tokens: &'a TokenSet,
    /// Every adapter.
    pub adapters: &'a Adapters,
    /// Everything a component may ask the application to do, which each target writes as the
    /// protocol the application implements.
    pub capabilities: &'a Capabilities,
    /// Every component in the project, so an emitter can write an index.
    pub components: &'a [Component],
    /// The Weft release doing the writing.
    pub weft_version: &'a str,
}
