//! Who owns each generated file.
//!
//! Weft writes a *managed* file and regenerates it whenever its source changes. It never writes a
//! *detached* one: that file belongs to whoever ejected it, and a build leaves it exactly as they
//! left it. The manifest is the authority on which is which — a header comment is a courtesy to a
//! reader, not a lock, and a build that trusted the header would overwrite a file somebody had
//! rewritten by hand.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

/// Where the manifest lives, relative to the project root.
pub const MANIFEST: &str = "weft/ownership.toml";

/// Every file the developer owns, by its path relative to the project root.
#[derive(Clone, Debug, Default)]
pub struct Ownership {
    detached: BTreeSet<String>,
}

impl Ownership {
    /// Read the manifest. A project without one owns nothing yet, which is the common case.
    pub fn load(root: &Path) -> Self {
        let Ok(text) = std::fs::read_to_string(root.join(MANIFEST)) else {
            return Self::default();
        };
        Self {
            detached: text
                .lines()
                .filter_map(|line| {
                    let line = line.trim();
                    let rest = line.strip_prefix("path")?.trim_start().strip_prefix('=')?;
                    Some(rest.trim().trim_matches('"').to_owned())
                })
                .filter(|path| !path.is_empty())
                .collect(),
        }
    }

    /// Whether this file is the developer's, by a path relative to the project root.
    pub fn is_detached(&self, relative: &Path) -> bool {
        self.detached.contains(&slashed(relative))
    }

    /// Take a file out of Weft's hands. True where it was not already out of them.
    pub fn detach(&mut self, relative: &Path) -> bool {
        self.detached.insert(slashed(relative))
    }

    /// How many files the developer owns.
    pub fn count(&self) -> usize {
        self.detached.len()
    }

    /// Write the manifest back, creating it where there is none.
    pub fn save(&self, root: &Path) -> std::io::Result<()> {
        let path = root.join(MANIFEST);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let mut text = String::from(
            "# Who owns each generated file.\n\
             #\n\
             # Weft writes a managed file and regenerates it whenever its source changes. It never\n\
             # writes a file listed here: that one belongs to whoever ejected it, and a build\n\
             # leaves it exactly as they left it. Remove an entry to hand a file back to Weft.\n",
        );
        for detached in &self.detached {
            text.push_str("\n[[detached]]\npath = \"");
            text.push_str(detached);
            text.push_str("\"\n");
        }
        std::fs::write(path, text)
    }
}

/// A path as the manifest writes it: one spelling on every platform.
fn slashed(path: &Path) -> String {
    path.components()
        .map(|part| part.as_os_str().to_string_lossy().into_owned())
        .collect::<Vec<_>>()
        .join("/")
}

/// The path a file is listed by: relative to the project root where it sits inside it.
pub fn relative(root: &Path, full: &Path) -> PathBuf {
    full.strip_prefix(root).unwrap_or(full).to_path_buf()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A directory of this test's own, named so two runs never share one.
    fn root_for(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "weft-ownership-{name}-{}-{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("a temporary directory");
        dir
    }

    #[test]
    fn a_detached_file_survives_a_round_trip() {
        let dir = root_for("round-trip");
        let root = dir.as_path();
        let mut ownership = Ownership::load(root);
        assert_eq!(ownership.count(), 0);
        assert!(ownership.detach(Path::new("ios/Generated/Weft/Card.swift")));
        assert!(!ownership.detach(Path::new("ios/Generated/Weft/Card.swift")));
        ownership.save(root).expect("the manifest is written");

        let read = Ownership::load(root);
        assert_eq!(read.count(), 1);
        assert!(read.is_detached(Path::new("ios/Generated/Weft/Card.swift")));
        assert!(!read.is_detached(Path::new("ios/Generated/Weft/Other.swift")));
    }
}
