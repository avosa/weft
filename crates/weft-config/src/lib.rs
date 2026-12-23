//! `weft.config` and `weft.lock`.
//!
//! A team declares its toolchain versions, minimum operating systems and reference platform
//! once. Every emitter generates code valid for exactly that profile, and the lock keeps every
//! laptop and CI machine generating the same thing.

mod config;
mod load;
mod lock;
mod platform;
mod supported;
mod version;

pub use config::{
    CONFIG_FILE, Config, Design, LOCK_FILE, Output, Project as ProjectPaths, Targets,
};
pub use load::{Project, check_versions, find_root, load, parse, resolve_auto};
pub use lock::{Lock, digest};
pub use platform::{Platform, UnknownPlatform};
pub use supported::Tool;
pub use version::{BadVersion, Pin, Supported, Version};
