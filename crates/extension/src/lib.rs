//! An emitter that is another program.
//!
//! A target Weft will never carry itself — a platform, a framework, one company's own — is a
//! command that reads a request on its input and writes files on its output. Nothing about it is
//! compiled into Weft: a team adds one to `weft.config`, and the next build generates for it.
//!
//! The protocol is versioned and the version travels in every message, so an extension written
//! against one release keeps working: a field added later is a field an older extension ignores,
//! and a request it cannot answer is answered with an error it names itself. The alternative —
//! linking against Rust — would tie every extension to one compiler build.

mod process;
mod protocol;

pub use process::{External, Spawned};
pub use protocol::{Describe, Emit, Emitted, PROTOCOL, Problem, Request, Response};
