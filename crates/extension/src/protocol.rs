//! What Weft sends an extension and what it expects back.
//!
//! Every message carries the protocol version. An extension reads it, and may answer a version it
//! does not know with a problem rather than guessing; Weft reads the version back and says plainly
//! that the extension is built for another release.

use serde::{Deserialize, Serialize};

/// The protocol this Weft release speaks.
///
/// It goes up only when an extension built for the old one would be wrong, never when a field is
/// added: an unknown field is one an older extension ignores, which is what `serde` does by
/// default on both sides.
pub const PROTOCOL: u32 = 1;

/// What Weft asks an extension to do.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "ask", rename_all = "kebab-case")]
pub enum Request {
    /// Say what you are. Asked once, before anything is generated.
    Describe {
        /// The protocol Weft speaks.
        protocol: u32,
    },
    /// Write the files for one component.
    Emit {
        /// The protocol Weft speaks.
        protocol: u32,
        /// Everything the emitter is given.
        #[serde(flatten)]
        emit: Box<Emit>,
    },
    /// Write the files a project needs once, such as its token definitions.
    EmitSupport {
        /// The protocol Weft speaks.
        protocol: u32,
        /// Everything the emitter is given.
        #[serde(flatten)]
        emit: Box<Emit>,
    },
}

/// Everything an extension is given to write one component, or a project's support files.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Emit {
    /// The component to write, absent for support files.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub component: Option<ir::Component>,
    /// Every other component the project holds, which this one may use.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub siblings: Vec<ir::Component>,
    /// Every token, resolved for every width class and appearance.
    pub tokens: serde_json::Value,
    /// What each component name becomes on this target.
    pub adapters: serde_json::Value,
    /// The project's configuration.
    pub config: serde_json::Value,
    /// The Weft release doing the asking, for the generated file's header.
    pub weft_version: String,
    /// The IR version the component is written in.
    pub ir_version: u32,
}

/// What an extension answers.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Response {
    /// What it is.
    Describe(Describe),
    /// The files it wrote.
    Emitted(Emitted),
    /// Why it could not.
    Problem(Problem),
}

/// What an extension says it is.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Describe {
    /// The protocol the extension speaks.
    pub protocol: u32,
    /// The target identifier it writes, such as `harmonyos`.
    pub target: String,
    /// The extension of the files it writes, without the dot.
    pub file_extension: String,
    /// One line for `weft targets`.
    #[serde(default)]
    pub describes: String,
    /// The smallest touch target the platform's guidelines ask for, in its own units.
    #[serde(default)]
    pub min_touch_target: Option<f32>,
    /// Where this target's build expects generated source, under its own build file.
    #[serde(default)]
    pub output_under: String,
    /// The toolchains it generates against.
    #[serde(default)]
    pub toolchains: Vec<Toolchain>,
}

/// One toolchain an extension generates against.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Toolchain {
    /// The key it has in `[targets]`.
    pub key: String,
    /// The oldest version it generates for.
    pub oldest: String,
    /// The newest version it generates for.
    pub newest: String,
    /// Where the version is read from when a project says `auto`.
    #[serde(default)]
    pub found_in: String,
    /// What the version is when a project says nothing.
    #[serde(default)]
    pub default_to: String,
}

/// The files an extension wrote.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Emitted {
    /// The protocol the extension speaks.
    pub protocol: u32,
    /// Each file, by the path it goes at under the target's output directory.
    pub files: Vec<File>,
}

/// One file an extension wrote.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct File {
    /// Where it goes, relative to the target's output directory.
    pub path: String,
    /// What it holds.
    pub text: String,
}

/// Why an extension could not answer.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Problem {
    /// The protocol the extension speaks.
    #[serde(default)]
    pub protocol: u32,
    /// What went wrong, in one line.
    pub problem: String,
    /// What to do about it, when the extension knows.
    #[serde(default)]
    pub help: String,
}

/// Every token, as JSON an extension can walk without a Weft dependency.
///
/// A token is a name, a kind, and a value per width class and appearance. The shape is flat on
/// purpose: an extension reads what it needs by key rather than reconstructing Weft's own types.
pub fn tokens(set: &tokens::TokenSet) -> serde_json::Value {
    let mut out = serde_json::Map::new();
    for (token, responsive) in set.iter() {
        let mut classes = serde_json::Map::new();
        for (class, themed) in responsive.entries() {
            let mut appearances = serde_json::Map::new();
            for theme in [ir::Theme::Light, ir::Theme::Dark] {
                appearances.insert(
                    theme.to_string(),
                    serde_json::to_value(themed.at(theme)).unwrap_or(serde_json::Value::Null),
                );
            }
            classes.insert(class.to_string(), serde_json::Value::Object(appearances));
        }
        out.insert(
            token.written(),
            serde_json::json!({ "kind": token.kind.to_string(), "at": classes }),
        );
    }
    serde_json::Value::Object(out)
}
