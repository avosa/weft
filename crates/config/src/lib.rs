//! `weft.config` and `weft.lock`.
//!
//! A team declares its toolchain versions, minimum operating systems and reference platform
//! once. Every emitter generates code valid for exactly that profile, and the lock keeps every
//! laptop and CI machine generating the same thing.

mod config;
mod load;
mod lock;
mod toolchains;
mod version;

pub use config::{
    CONFIG_FILE, Config, Design, Extension, LOCK_FILE, Models, Output, Project as ProjectPaths,
    Targets, TokenLayer, Viewport,
};
pub use load::{
    Project, check_reference, check_versions, detect_catalog, detect_package, detect_swift,
    find_root, key_span, load, parse, resolve_auto,
};
pub use lock::{Lock, digest};
pub use version::{BadVersion, Pin, Supported, Version};

pub use toolchains::{Defaults, Toolchain, Toolchains};
