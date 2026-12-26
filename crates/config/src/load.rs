//! Finding, reading and checking `weft.config` and `weft.lock`, reporting through diagnostics
//! rather than panicking or printing.

use std::path::{Path, PathBuf};

use diag::{Code, Diagnostic, Report, SourceFile, Span};

use crate::config::{CONFIG_FILE, Config, LOCK_FILE};
use crate::lock::Lock;
use crate::toolchains::{Defaults, Toolchains};
use crate::version::{Pin, Version};

/// A project root, the configuration it holds, and the lock beside it.
#[derive(Clone, Debug)]
pub struct Project {
    /// The directory holding `weft.config`.
    pub root: PathBuf,
    /// The configuration as written.
    pub config: Config,
    /// The lock, when the project has one.
    pub lock: Option<Lock>,
}

impl Project {
    /// A path inside the project, from a path the configuration wrote.
    pub fn path(&self, relative: impl AsRef<Path>) -> PathBuf {
        self.root.join(relative)
    }

    /// Where the configuration file is.
    pub fn config_path(&self) -> PathBuf {
        self.root.join(CONFIG_FILE)
    }

    /// Where the lock file is, whether or not it exists.
    pub fn lock_path(&self) -> PathBuf {
        self.root.join(LOCK_FILE)
    }
}

/// The directory holding `weft.config`, searching `start` and every parent.
pub fn find_root(start: &Path) -> Option<PathBuf> {
    let mut dir = Some(start);
    while let Some(current) = dir {
        if current.join(CONFIG_FILE).is_file() {
            return Some(current.to_path_buf());
        }
        dir = current.parent();
    }
    None
}

/// Read the project rooted at or above `start`.
///
/// Returns `None` when the configuration is missing or unreadable; the report says why.
pub fn load(start: &Path, defaults: &Defaults, report: &mut Report) -> Option<Project> {
    let Some(root) = find_root(start) else {
        report.push(
            Diagnostic::error(Code::ConfigMissing)
                .message(format!(
                    "no {CONFIG_FILE} in {} or any parent directory",
                    start.display()
                ))
                .help("run `weft init` in the root of your repository"),
        );
        return None;
    };

    let config_path = root.join(CONFIG_FILE);
    let text = match std::fs::read_to_string(&config_path) {
        Ok(text) => text,
        Err(error) => {
            report.push(Diagnostic::error(Code::ConfigInvalid).message(format!(
                "{} could not be read: {error}",
                config_path.display()
            )));
            return None;
        }
    };
    report.add_source(SourceFile::new(&config_path, text.clone()));

    let mut config = parse(&config_path, &text, report)?;
    // A project that places a target nowhere writes where that target's own build expects it,
    // which is the emitter's knowledge rather than the compiler's.
    for target in config.project.targets.clone() {
        if config.output.is_placed(&target) {
            continue;
        }
        if let Some(directory) = defaults.output(target.as_str()) {
            config.output.place(target, directory.clone());
        }
    }
    check_versions(&config_path, &text, &config, &defaults.toolchains, report);
    check_reference(&config_path, &text, &config, report);

    let lock = read_lock(&root, &config, report);
    Some(Project { root, config, lock })
}

/// Parse configuration text, turning a TOML error into a diagnostic that points at the line.
pub fn parse(path: &Path, text: &str, report: &mut Report) -> Option<Config> {
    match toml::from_str::<Config>(text) {
        Ok(config) => Some(config),
        Err(error) => {
            let span = error.span().map_or(Span::ZERO, |r| {
                Span::new(
                    u32::try_from(r.start).unwrap_or(0),
                    u32::try_from(r.end).unwrap_or(0),
                )
            });
            let message = error.message().to_owned();
            let unknown = message.contains("unknown field");
            let code = if unknown {
                Code::ConfigUnknownKey
            } else {
                Code::ConfigInvalid
            };
            let mut diagnostic = Diagnostic::error(code)
                .message(first_line(&message))
                .at(path, span, "here");
            if let Some(help) = unknown.then(|| suggest_key(&message)).flatten() {
                diagnostic = diagnostic.help(help);
            }
            report.push(diagnostic);
            None
        }
    }
}

fn first_line(message: &str) -> String {
    message.lines().next().unwrap_or(message).trim().to_owned()
}

/// Turn serde's report of an unknown field into a "did you mean" line.
fn suggest_key(message: &str) -> Option<String> {
    let name = between(message, "unknown field `", "`")?;
    let list = message.split("expected one of ").nth(1)?;
    let candidates: Vec<&str> = list
        .split(',')
        .filter_map(|c| between(c, "`", "`"))
        .collect();
    diag::did_you_mean(name, candidates.iter().copied())
        .or_else(|| Some(format!("the keys here are {}", candidates.join(", "))))
}

fn between<'a>(text: &'a str, open: &str, close: &str) -> Option<&'a str> {
    let rest = text.split_once(open)?.1;
    rest.split_once(close).map(|(inner, _)| inner)
}

/// Report any pinned version this Weft release does not generate for.
pub fn check_versions(
    path: &Path,
    text: &str,
    config: &Config,
    toolchains: &Toolchains,
    report: &mut Report,
) {
    let targets = &config.targets;
    for key in targets.keys() {
        // A key nothing in this build declared is either a flag an emitter reads for itself or a
        // misspelling. Only the emitters know which, so the suggestion comes from their keys.
        let Some(toolchain) = toolchains.get(key) else {
            if targets.pin(key) == Pin::Auto && !targets.flag(key) {
                continue;
            }
            report.push(unknown_target_key(path, text, key, toolchains));
            continue;
        };
        let Pin::Fixed(version) = targets.pin(key) else {
            continue;
        };
        if toolchain.supported.accepts(&version) {
            continue;
        }
        report.push(
            Diagnostic::error(Code::TargetVersionUnsupported)
                .message(format!(
                    "this Weft release generates for {key} {}, not {version}",
                    toolchain.supported
                ))
                .at(path, key_span(text, key), "pinned here")
                .help(format!(
                    "set `{key} = \"{}\"`, or upgrade Weft",
                    toolchain.supported.newest
                )),
        );
    }
}

/// A `[targets]` key nothing in this build knows, with the nearest one that is known.
fn unknown_target_key(path: &Path, text: &str, key: &str, toolchains: &Toolchains) -> Diagnostic {
    let known: Vec<&str> = toolchains.keys().collect();
    let diagnostic = Diagnostic::error(Code::ConfigUnknownKey)
        .message(format!("`{key}` is not a key in `[targets]`"))
        .at(path, key_span(text, key), "written here");
    match diag::closest(key, known.iter().copied()) {
        Some(found) => diagnostic.help(format!("did you mean `{found}`?")),
        None => diagnostic.help(format!("the keys here are {}", known.join(", "))),
    }
}

/// The reference target's design is what the others follow, so the project has to generate for it.
pub fn check_reference(path: &Path, text: &str, config: &Config, report: &mut Report) {
    let reference = &config.design.reference;
    if config.generates(reference) {
        return;
    }
    let listed: Vec<String> = config.targets().iter().map(ToString::to_string).collect();
    let mut diagnostic = Diagnostic::error(Code::ReferenceUnknown)
        .message(format!(
            "`{reference}` is the reference, and this project does not generate for it"
        ))
        .at(path, key_span(text, "reference"), "named here")
        .help(format!(
            "add `{reference}` to `[project] targets`, or make the reference one of {}",
            listed.join(", ")
        ));
    if let Some(found) = diag::closest(reference.as_str(), listed.iter().map(String::as_str)) {
        diagnostic = diagnostic.help(format!("did you mean `{found}`?"));
    }
    report.push(diagnostic);
}

/// The span of `key = ...` in the configuration text, so a diagnostic points at its own line.
pub fn key_span(text: &str, key: &str) -> Span {
    let mut offset = 0usize;
    for line in text.lines() {
        let trimmed = line.trim_start();
        if trimmed.starts_with(key) && trimmed[key.len()..].trim_start().starts_with('=') {
            let indent = line.len() - trimmed.len();
            let start = offset + indent;
            return Span::new(
                u32::try_from(start).unwrap_or(0),
                u32::try_from(start + line.trim_end().len() - indent).unwrap_or(0),
            );
        }
        offset += line.len() + 1;
    }
    Span::ZERO
}

fn read_lock(root: &Path, config: &Config, report: &mut Report) -> Option<Lock> {
    let path = root.join(LOCK_FILE);
    let text = std::fs::read_to_string(&path).ok()?;
    report.add_source(SourceFile::new(&path, text.clone()));
    match toml::from_str::<Lock>(&text) {
        Ok(lock) => {
            if !lock.matches(config) {
                report.push(
                    Diagnostic::warning(Code::LockMismatch)
                        .message(format!(
                            "{LOCK_FILE} was written from a different {CONFIG_FILE}"
                        ))
                        .at(&path, Span::ZERO, "this lock is out of date")
                        .help("run `weft upgrade` to resolve the new profile and rewrite the lock"),
                );
            }
            Some(lock)
        }
        Err(error) => {
            report.push(
                Diagnostic::error(Code::ConfigInvalid)
                    .message(format!(
                        "{LOCK_FILE} could not be read: {}",
                        first_line(error.message())
                    ))
                    .at(&path, Span::ZERO, "here")
                    .help("delete the lock and run `weft upgrade` to write a fresh one"),
            );
            None
        }
    }
}

/// Resolve every `auto` pin by reading the project's own files.
///
/// A version Weft cannot find stays unresolved rather than being guessed, and `weft doctor`
/// reports it.
pub fn resolve_auto<'a>(project: &Project, toolchains: &'a Toolchains) -> Vec<(&'a str, Version)> {
    let mut resolved = Vec::new();
    let targets = &project.config.targets;
    for key in toolchains.keys() {
        let found = match targets.pin(key) {
            Pin::Fixed(version) => Some(version),
            // Where a version is read from when a project says `auto` is the emitter's knowledge:
            // a Gradle catalog means nothing to the compiler, and a target added from outside
            // names its own place to look.
            Pin::Auto => toolchains.get(key).and_then(|found| {
                (found.detect)(&project.root).or_else(|| found.default_to.clone())
            }),
        };
        if let Some(version) = found {
            resolved.push((key, version));
        }
    }
    resolved.sort_by_key(|(key, _)| *key);
    resolved
}

/// The Swift tools version from a `Package.swift` manifest comment.
pub fn detect_swift(root: &Path) -> Option<Version> {
    let text = read_first(root, &["Package.swift", "ios/Package.swift"])?;
    let line = text.lines().find(|l| l.contains("swift-tools-version"))?;
    let digits = line
        .split(':')
        .nth(1)
        .or_else(|| line.split("version").nth(1))?;
    digits.trim().trim_matches('"').parse().ok()
}

/// A version from a Gradle version catalog entry such as `kotlin = "2.5.0"`.
pub fn detect_catalog(root: &Path, key: &str) -> Option<Version> {
    let text = read_first(
        root,
        &[
            "gradle/libs.versions.toml",
            "android/gradle/libs.versions.toml",
        ],
    )?;
    let table = text.parse::<toml::Table>().ok()?;
    let versions = table.get("versions")?.as_table()?;
    versions.get(key)?.as_str()?.parse().ok()
}

/// A dependency version from a `package.json`, with any range prefix removed.
pub fn detect_package(root: &Path, name: &str) -> Option<Version> {
    let text = read_first(root, &["package.json", "web/package.json"])?;
    let value: serde_json::Value = serde_json::from_str(&text).ok()?;
    for field in ["dependencies", "devDependencies"] {
        if let Some(found) = value
            .get(field)
            .and_then(|d| d.get(name))
            .and_then(|v| v.as_str())
        {
            return found
                .trim_start_matches(['^', '~', '>', '=', 'v', ' '])
                .parse()
                .ok();
        }
    }
    None
}

fn read_first(root: &Path, candidates: &[&str]) -> Option<String> {
    candidates
        .iter()
        .find_map(|c| std::fs::read_to_string(root.join(c)).ok())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp() -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "weft-config-{}-{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn reports_a_missing_config_with_the_command_that_writes_one() {
        let dir = temp();
        let mut report = Report::new();
        assert!(load(&dir, &Defaults::new(), &mut report).is_none());
        let text = report.render(diag::Color::Never, false);
        assert!(text.contains("E0001"), "{text}");
        assert!(text.contains("weft init"), "{text}");
    }

    #[test]
    fn finds_the_root_from_a_nested_directory() {
        let dir = temp();
        std::fs::write(dir.join(CONFIG_FILE), "[design]\nreference = \"web\"\n").unwrap();
        let nested = dir.join("web/src/components");
        std::fs::create_dir_all(&nested).unwrap();
        let mut report = Report::new();
        let project = load(&nested, &Defaults::new(), &mut report).unwrap();
        assert_eq!(project.root, dir);
        assert_eq!(project.config.design.reference.as_str(), "web");
        assert!(
            !report.has_errors(),
            "{}",
            report.render(diag::Color::Never, false)
        );
    }

    #[test]
    fn a_misspelled_key_names_the_one_that_was_meant() {
        // What keys `[targets]` allows is the emitters' knowledge, so a misspelling is caught
        // against what they declared rather than against a list the compiler keeps.
        let text = "[targets]\nios_mim = \"17\"\n";
        let mut report = Report::new();
        let config = parse(Path::new("weft.config"), text, &mut report).expect("it parses");
        let mut toolchains = Toolchains::new();
        toolchains.declare(
            "ios_min",
            "16",
            "27",
            "the deployment target",
            |_| None,
            "17",
        );
        let mut source = Report::new();
        source.add_source(SourceFile::new("weft.config", text));
        check_versions(
            Path::new("weft.config"),
            text,
            &config,
            &toolchains,
            &mut source,
        );
        let rendered = source.render(diag::Color::Never, false);
        assert!(rendered.contains("E0003"), "{rendered}");
        assert!(rendered.contains("ios_min"), "{rendered}");
    }

    #[test]
    fn an_unsupported_version_points_at_its_own_line() {
        let text = "[targets]\nkotlin = \"3.0\"\n";
        let mut report = Report::new();
        let config = parse(Path::new("weft.config"), text, &mut report).unwrap();
        let mut source = Report::new();
        source.add_source(SourceFile::new("weft.config", text));
        let mut toolchains = Toolchains::new();
        toolchains.declare(
            "kotlin",
            "2.4",
            "2.5",
            "the Gradle version catalog",
            |root| detect_catalog(root, "kotlin"),
            "",
        );
        check_versions(
            Path::new("weft.config"),
            text,
            &config,
            &toolchains,
            &mut source,
        );
        let rendered = source.render(diag::Color::Never, false);
        assert!(rendered.contains("E0006"), "{rendered}");
        assert!(rendered.contains("weft.config:2:1"), "{rendered}");
        assert!(rendered.contains("2.4 to 2.5"), "{rendered}");
    }

    #[test]
    fn a_reference_the_project_does_not_generate_for_is_refused() {
        let text = "[project]\ntargets = [\"ios\", \"web\"]\n[design]\nreference = \"android\"\n";
        let mut report = Report::new();
        let config = parse(Path::new("weft.config"), text, &mut report).unwrap();
        report.add_source(SourceFile::new("weft.config", text));
        check_reference(Path::new("weft.config"), text, &config, &mut report);
        let rendered = report.render(diag::Color::Never, false);
        assert!(rendered.contains("E0005"), "{rendered}");
        assert!(rendered.contains("weft.config:4:1"), "{rendered}");
    }

    #[test]
    fn a_reference_on_a_target_the_project_generates_for_passes() {
        let text = "[project]\ntargets = [\"harmonyos\"]\n[design]\nreference = \"harmonyos\"\n";
        let mut report = Report::new();
        let config = parse(Path::new("weft.config"), text, &mut report).unwrap();
        check_reference(Path::new("weft.config"), text, &config, &mut report);
        assert!(
            !report.has_errors(),
            "{}",
            report.render(diag::Color::Never, false)
        );
    }

    #[test]
    fn resolves_auto_versions_from_the_projects_own_files() {
        let dir = temp();
        std::fs::write(
            dir.join(CONFIG_FILE),
            "[targets]\nswift = \"auto\"\nvue = \"auto\"\n",
        )
        .unwrap();
        std::fs::write(dir.join("Package.swift"), "// swift-tools-version:6.3\n").unwrap();
        std::fs::write(
            dir.join("package.json"),
            r#"{"dependencies":{"vue":"^3.5.13"},"devDependencies":{"vite":"8.1.0"}}"#,
        )
        .unwrap();
        std::fs::create_dir_all(dir.join("gradle")).unwrap();
        std::fs::write(
            dir.join("gradle/libs.versions.toml"),
            "[versions]\nkotlin = \"2.5.0\"\n",
        )
        .unwrap();
        let mut report = Report::new();
        let project = load(&dir, &Defaults::new(), &mut report).unwrap();
        let mut toolchains = Toolchains::new();
        for (key, place) in [
            ("swift", "the Xcode project"),
            ("kotlin", "the Gradle version catalog"),
            ("vue", "the package file"),
            ("vite", "the package file"),
        ] {
            toolchains.declare(
                key,
                "0",
                "99",
                place,
                match key {
                    "swift" => detect_swift,
                    "kotlin" => |root| detect_catalog(root, "kotlin"),
                    "vite" => |root| detect_package(root, "vite"),
                    _ => |root| detect_package(root, "vue"),
                },
                "",
            );
        }
        toolchains.declare(
            "ios_min",
            "0",
            "99",
            "the deployment target",
            |_| None,
            "17",
        );
        let resolved = resolve_auto(&project, &toolchains);
        let find = |key: &str| {
            resolved
                .iter()
                .find(|(t, _)| *t == key)
                .map(|(_, v)| v.to_string())
        };
        assert_eq!(find("swift").as_deref(), Some("6.3"));
        assert_eq!(find("vue").as_deref(), Some("3.5.13"));
        assert_eq!(find("kotlin").as_deref(), Some("2.5.0"));
        assert_eq!(find("vite").as_deref(), Some("8.1.0"));
        assert_eq!(find("ios_min").as_deref(), Some("17"));
    }

    #[test]
    fn an_out_of_date_lock_warns_without_stopping_the_build() {
        let dir = temp();
        // A name of its own, so the lock written from the defaults no longer matches it.
        std::fs::write(dir.join(CONFIG_FILE), "[project]\nname = \"ledger\"\n").unwrap();
        let other = Config::default();
        let lock = Lock::new("0.0.0", 1, &other, &[]);
        std::fs::write(dir.join(LOCK_FILE), lock.to_toml()).unwrap();
        let mut report = Report::new();
        let project = load(&dir, &Defaults::new(), &mut report).unwrap();
        assert!(project.lock.is_some());
        assert!(!report.has_errors());
        assert_eq!(report.warning_count(), 1);
        assert!(report.render(diag::Color::Never, false).contains("E0004"));
    }
}
