//! `weft audit`: read-only. What the UI in a codebase is, and what of it Weft could carry.
//!
//! Before anybody converts a component, this says how much of an existing application would come
//! across, so a migration target is a number rather than a hope.
//!
//! Most of a codebase is not UI at all. A file that declares no view is not a broken component,
//! and counting it as one says an application is nought per cent ready when it is nothing of the
//! kind — which is what this said about a real application until it was made to look for views
//! rather than to parse everything it found.
//!
//! What it looks for, per language, is a view: a `struct` conforming to `View`, a `@Composable
//! fun`, a single-file component. Then, of those, which are already Weft's, which are arrangement
//! over data and could be, and which hold something only a platform can draw. And across the
//! directories it was given — a repository with a client in each — which views are written more
//! than once, because one component written three times is the thing this compiler exists to stop.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use diag::{Code, Color, Report};
use ir::Language;

use crate::report;

/// What a file turned out to be.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    /// A view Weft already writes.
    Weft,
    /// A view written by hand that Weft could read as it stands.
    Ready,
    /// A view written by hand in the platform's own words, which is every view before it is
    /// converted. Not a blocker: it is the work.
    Native,
    /// A view written by hand that Weft cannot read yet, with the first reason.
    Blocked,
    /// A view written by hand that holds something only a platform can draw.
    Platform,
}

/// One view the audit found.
#[derive(Clone, Debug)]
struct View {
    /// Where it is.
    path: PathBuf,
    /// What it is called, which is how duplication across clients is spotted.
    name: String,
    /// Every other view the same file declares. A file is one file to convert, so the first name
    /// is the file's; but a view standing in two clients is a duplicate wherever it is written, and
    /// a file named for one of its views used to hide the rest from that reading entirely.
    beside: Vec<String>,
    /// What it turned out to be.
    kind: Kind,
    /// Why it is blocked, where it is.
    reason: Option<(Code, String)>,
    /// What only a platform can draw, where it holds any.
    feel: Vec<&'static str>,
    /// Every name it draws, which is how a mapping is told from a copy.
    draws: BTreeSet<String>,
}

/// What an audit found.
#[derive(Debug, Default)]
pub struct Audit {
    /// Every view, in the order they were walked.
    views: Vec<View>,
    /// How many files held no view at all.
    not_ui: usize,
    /// How many files were walked.
    files: usize,
    /// Which directory each view came from, so duplication can name the clients.
    roots: BTreeMap<PathBuf, String>,
    /// Every name the project's adapters claim, which is meant to be written once per client.
    adapters: BTreeSet<String>,
}

impl Audit {
    /// Every view Weft can read as it stands, which is what `weft import` takes.
    pub fn ready(&self) -> Vec<PathBuf> {
        self.views
            .iter()
            .filter(|view| view.kind == Kind::Ready)
            .map(|view| view.path.clone())
            .collect()
    }

    /// How many views Weft could not read, which is what is left after an import.
    pub fn blocked(&self) -> usize {
        self.of(Kind::Blocked) + self.of(Kind::Platform)
    }

    /// How many views were found.
    pub fn total(&self) -> usize {
        self.views.len()
    }

    fn of(&self, kind: Kind) -> usize {
        self.views.iter().filter(|view| view.kind == kind).count()
    }

    /// What the platform keeps, and how many views keep each, most common first. A team reading
    /// this is deciding what to leave alone, and the shape of that decision is the list.
    fn kept(&self) -> Vec<(&'static str, usize)> {
        let mut counted: BTreeMap<&'static str, usize> = BTreeMap::new();
        for view in &self.views {
            if view.kind != Kind::Platform {
                continue;
            }
            for what in &view.feel {
                *counted.entry(what).or_default() += 1;
            }
        }
        let mut ordered: Vec<(&'static str, usize)> = counted.into_iter().collect();
        ordered.sort_by_key(|(what, count)| (std::cmp::Reverse(*count), *what));
        ordered
    }

    /// Every reason a view is blocked, most common first.
    pub fn reasons(&self) -> Vec<(Code, usize)> {
        let mut counted: BTreeMap<Code, usize> = BTreeMap::new();
        for view in &self.views {
            if let Some((code, _)) = &view.reason {
                *counted.entry(*code).or_default() += 1;
            }
        }
        let mut ordered: Vec<(Code, usize)> = counted.into_iter().collect();
        ordered.sort_by_key(|(code, count)| (std::cmp::Reverse(*count), *code));
        ordered
    }

    /// What stopped the views one code stopped, grouped by the shape of the refusal: how many
    /// times each shape appeared, and the few things that caused it most.
    ///
    /// A message names the thing it refused in backticks, so the words around it are the shape and
    /// the backticked part is the cause. One decision usually covers a whole shape.
    fn shapes(&self, code: Code) -> Vec<(String, usize, Vec<String>)> {
        let mut by_shape: BTreeMap<String, (usize, BTreeMap<String, usize>)> = BTreeMap::new();
        for view in &self.views {
            let Some((held, message)) = &view.reason else {
                continue;
            };
            if *held != code {
                continue;
            }
            let (shape, cause) = shape_of(message);
            let entry = by_shape.entry(shape).or_default();
            entry.0 += 1;
            if let Some(cause) = cause {
                *entry.1.entry(cause).or_default() += 1;
            }
        }
        let mut shapes: Vec<(String, usize, Vec<String>)> = by_shape
            .into_iter()
            .map(|(shape, (count, causes))| {
                let mut ranked: Vec<(String, usize)> = causes.into_iter().collect();
                ranked.sort_by(|left, right| right.1.cmp(&left.1).then(left.0.cmp(&right.0)));
                let named = ranked
                    .into_iter()
                    .take(6)
                    .map(|(cause, times)| {
                        if times > 1 {
                            format!("{cause} ({times})")
                        } else {
                            cause
                        }
                    })
                    .collect();
                (shape, count, named)
            })
            .collect();
        shapes.sort_by(|left, right| right.1.cmp(&left.1).then(left.0.cmp(&right.0)));
        shapes.truncate(6);
        shapes
    }

    /// Names in different clients that are likely one thing called two things.
    ///
    /// `check-names` holds one name to one thing. This is the other direction, which no check can
    /// prove: a person's row was `GraphAccountRow` on one client and `AccountRow` on two others,
    /// so nothing paired them and the work hid. Two names are put together here when they are
    /// made of the same words — all of one's inside the other's, or two words in common — because
    /// that is what a reader would notice, and a reader is who this is for.
    fn called_two_things(&self) -> Vec<(String, String, Vec<String>)> {
        let shared = self.shared();
        let mut seen: Vec<(&str, &str)> = Vec::new();
        for view in &self.views {
            if view.kind == Kind::Weft
                || shared.contains(view.name.as_str())
                || self.adapters.contains(view.name.as_str())
            {
                continue;
            }
            let Some(root) = self.root_of(&view.path) else {
                continue;
            };
            seen.push((view.name.as_str(), root));
        }
        seen.sort_unstable();
        seen.dedup();
        let mut out: Vec<(String, String, Vec<String>)> = Vec::new();
        for (at, (name, root)) in seen.iter().enumerate() {
            for (other, elsewhere) in seen.iter().skip(at + 1) {
                if root == elsewhere || name == other {
                    continue;
                }
                let words = kinship(name, other);
                if words.is_empty() {
                    continue;
                }
                let pair = ((*name).to_owned(), (*other).to_owned(), words);
                // The same two names turn up once per pair of clients they sit in, and a pair is
                // one thing to look at however many places it is in.
                if !out
                    .iter()
                    .any(|(one, two, _)| *one == pair.0 && *two == pair.1)
                {
                    out.push(pair);
                }
            }
        }
        // The pairs sharing the most first: the more words two names have in common, the more
        // likely they are the same thing.
        out.sort_by(|left, right| {
            right
                .2
                .len()
                .cmp(&left.2.len())
                .then_with(|| left.0.cmp(&right.0))
        });
        out.truncate(20);
        out
    }

    /// Every name Weft writes, which is what a mapping maps onto.
    fn shared(&self) -> BTreeSet<&str> {
        self.views
            .iter()
            .filter(|view| view.kind == Kind::Weft)
            .map(|view| view.name.as_str())
            .collect()
    }

    /// Every name that is a view in more than one of the directories audited, with those
    /// directories. One component written three times is what this compiler exists to stop, and a
    /// name standing in three clients at once is how it looks from outside.
    fn written_more_than_once(&self) -> Vec<(String, Vec<String>)> {
        let shared = self.shared();
        let mut by_name: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
        for view in &self.views {
            if view.kind == Kind::Weft {
                continue;
            }
            // A view that holds a canvas, a gesture, a camera, a player or text entry is the
            // platform's by the division Weft draws, so it will never be one definition and
            // listing it as work is listing work nobody should do. What stands beside it in the
            // same file is read on its own terms: a viewer holding a gesture says nothing about
            // the screen written under it.
            let platform = view.kind == Kind::Platform;
            // An adapter is meant to be written once per client; that is what an adapter is for.
            if self.adapters.contains(view.name.as_str()) {
                continue;
            }
            // A view that draws a shared component is the mapping between the app's own data and
            // one arrangement, which is where that mapping belongs. Counting it as a copy would
            // ask somebody to remove the very thing one source needs.
            if view
                .draws
                .iter()
                .any(|drawn| shared.contains(drawn.as_str()))
            {
                continue;
            }
            let Some(root) = self.root_of(&view.path) else {
                continue;
            };
            // Every name the file declares, not only the one the file is named for: a client that
            // keeps two views in one file was invisible to this reading, so a view written in all
            // three read as written in two.
            if !platform {
                by_name.entry(&view.name).or_default().insert(root);
            }
            for beside in &view.beside {
                by_name.entry(beside).or_default().insert(root);
            }
        }
        let mut out: Vec<(String, Vec<String>)> = by_name
            .into_iter()
            .filter(|(_, roots)| roots.len() > 1)
            .map(|(name, roots)| {
                (
                    name.to_owned(),
                    roots.into_iter().map(ToOwned::to_owned).collect(),
                )
            })
            .collect();
        // The ones in the most places first: a view in three clients is three times the work of
        // one in two.
        out.sort_by_key(|(name, roots)| (std::cmp::Reverse(roots.len()), name.clone()));
        out
    }

    fn root_of(&self, path: &Path) -> Option<&str> {
        self.roots
            .iter()
            .filter(|(root, _)| path.starts_with(root))
            .max_by_key(|(root, _)| root.as_os_str().len())
            .map(|(_, name)| name.as_str())
    }
}

/// What only a platform can draw, by the spelling each language says it in.
///
/// Weft owns arrangement; the platform keeps feel. A view holding any of these is one a team
/// should expect to keep writing by hand, and saying so up front is worth more than discovering
/// it halfway through a conversion.
/// An animation is not on this list: Weft has motion, and a view that fades something in is still
/// arrangement. What is here is what a platform draws itself, with no arrangement to share.
/// How many ready views the report names before it asks for `--every`, which is the same twenty
/// the repeated-name list stops at.
const READY_SHOWN: usize = 20;

const FEEL: [(&str, &str); 6] = [
    (
        "a canvas",
        "Canvas(|drawRect|<canvas|CGContext|drawIntoLayer|DrawScope",
    ),
    (
        "a gesture",
        "DragGesture|MagnifyGesture|detectDragGestures|detectTransformGestures|onpointerdown",
    ),
    (
        "text entry",
        "TextField|TextEditor|BasicTextField|<input|<textarea|contenteditable",
    ),
    (
        "a camera",
        "AVCaptureSession|CameraProvider|getUserMedia|ImageCapture",
    ),
    (
        "a player",
        "AVPlayer|ExoPlayer|MediaItem|<video|HTMLVideoElement",
    ),
    ("a map", "MKMapView|GoogleMap|mapboxgl|maplibre"),
];

/// Read every file under each directory without changing anything.
pub fn audit(directories: &[(PathBuf, String)], language: Option<&Language>) -> Audit {
    let registry = registry::build();
    let mut audit = Audit::default();
    // A project says what its adapters are, and an adapter is meant to be written once per
    // client, so those names are read before anything is counted as written twice.
    for (directory, _) in directories {
        audit.adapters.extend(adapter_names(directory));
    }
    for (directory, name) in directories {
        audit.roots.insert(directory.clone(), name.clone());
        let mut found = Vec::new();
        walk(directory, &mut found);
        for path in found {
            audit.files += 1;
            let Ok(text) = std::fs::read_to_string(&path) else {
                continue;
            };
            let file = path
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or_default();
            // A reader claims a file by its ending, which says which language it is written in;
            // whether it holds a view at all is a separate question, and the one that matters.
            let reader = registry.reader_for(file);
            if let (Some(reader), Some(wanted)) = (reader.as_ref(), language)
                && &reader.language() != wanted
            {
                continue;
            }
            let declared = view_names(file, &text);
            let Some((name, own)) = declared.first().cloned() else {
                audit.not_ui += 1;
                continue;
            };
            // What the platform keeps is read from the declaration's own lines, not the file's: a
            // client that keeps a viewer holding a gesture beside a screen that holds none had the
            // whole file read as the platform's, and the screen beside it was never counted at all.
            let beside: Vec<String> = declared
                .iter()
                .skip(1)
                .filter(|(_, lines)| !FEEL.iter().any(|(_, pattern)| matches(lines, pattern)))
                .map(|(beside, _)| beside.clone())
                .collect();
            let feel: Vec<&'static str> = FEEL
                .iter()
                .filter(|(_, pattern)| matches(&own, pattern))
                .map(|(what, _)| *what)
                .collect();
            let draws = reaches_for(&text);
            if generated(&text) {
                audit.views.push(View {
                    path,
                    name,
                    beside,
                    kind: Kind::Weft,
                    reason: None,
                    feel,
                    draws,
                });
                continue;
            }
            // A composable that only raises an effect and remembers a token draws nothing: it is
            // work the app does while a screen is up, not a view anybody could share.
            if draws
                .iter()
                .all(|held| EFFECTS.contains(&held.as_str()) || held.starts_with("remember"))
            {
                audit.not_ui += 1;
                continue;
            }
            let (kind, reason) = match reader {
                None => (Kind::Blocked, None),
                Some(reader) => {
                    let mut report = Report::new();
                    let read = reader.read(&path, &text, &mut report);
                    if read.is_some() && !report.has_errors() {
                        (Kind::Ready, None)
                    } else {
                        let first = report
                            .diagnostics()
                            .iter()
                            .find(|d| d.is_error())
                            .map(|d| (d.code, d.message.clone()));
                        (Kind::Blocked, first)
                    }
                }
            };
            // A view the reader says declares no Weft component is a view written in the
            // platform's own words, which is every view before somebody converts it. Counting it
            // as broken is what said a real application was nought per cent ready.
            let kind = match (&kind, reason.as_ref().map(|(code, _)| *code)) {
                (Kind::Blocked, Some(Code::NotAComponent)) if feel.is_empty() => Kind::Native,
                (Kind::Blocked, Some(Code::NotAComponent)) => Kind::Platform,
                // A view that holds something only a platform can draw is not blocked by the
                // compiler: it is one the platform keeps, and saying which is which is the point.
                (Kind::Blocked, _) if !feel.is_empty() => Kind::Platform,
                _ => kind,
            };
            let reason = match kind {
                Kind::Native | Kind::Platform => None,
                _ => reason,
            };
            audit.views.push(View {
                path,
                name,
                beside,
                kind,
                reason,
                feel,
                draws,
            });
        }
    }
    audit
}

/// Every name a project's adapters claim: the adapter itself and the symbol each target maps it
/// to, as that target writes it.
///
/// An adapter is meant to be written once per client — that is the whole point of one — so its
/// implementations are the architecture working, not duplication. A project writes them down, so
/// the audit reads them rather than guessing.
fn adapter_names(start: &Path) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    let mut quiet = Report::new();
    // A codebase keeps its Weft project beside its clients as often as above them: the audit is
    // pointed at `ios` and `android`, and the project is their sibling. So each directory above
    // is asked, and each of its own children too.
    let mut tried: Vec<PathBuf> = vec![start.to_path_buf()];
    for parent in start.ancestors() {
        let Ok(entries) = std::fs::read_dir(parent) else {
            continue;
        };
        for entry in entries.filter_map(Result::ok) {
            let path = entry.path();
            if path.join("weft.config").is_file() {
                tried.push(path);
            }
        }
    }
    let Some(project) = tried
        .iter()
        .find_map(|held| config::load(held, &config::Defaults::default(), &mut quiet))
    else {
        return out;
    };
    let directory = project.root.join(&project.config.project.adapters);
    let Ok(entries) = std::fs::read_dir(&directory) else {
        return out;
    };
    for entry in entries.filter_map(Result::ok) {
        let path = entry.path();
        if path.extension().is_none_or(|held| held != "toml") {
            continue;
        }
        let Ok(text) = std::fs::read_to_string(&path) else {
            continue;
        };
        for line in text.lines() {
            let line = line.trim();
            // A table names the adapter; a target line names what that target calls it, which is
            // the view a client actually holds.
            if let Some(name) = line
                .strip_prefix('[')
                .and_then(|rest| rest.strip_suffix(']'))
            {
                out.insert(name.to_owned());
            } else if let Some((_, symbol)) = line.split_once(" = ") {
                let symbol = symbol.trim().trim_matches('"');
                if let Some(last) = symbol
                    .rsplit(['.', '/'])
                    .next()
                    .map(|held| held.trim_end_matches(".vue"))
                    && !last.is_empty()
                    && last.starts_with(|first: char| first.is_ascii_uppercase())
                {
                    out.insert(last.to_owned());
                }
            }
        }
    }
    out
}

/// What a composable reaches for when it is doing work rather than drawing: an effect, a value it
/// remembers, a scope it keeps.
///
/// A composable that reaches for nothing else draws nothing, however capitalised its name is, so
/// it is not a view and counting it as one asks somebody to share something with no arrangement
/// in it.
const EFFECTS: [&str; 7] = [
    "SideEffect",
    "DisposableEffect",
    "LaunchedEffect",
    "Unit",
    "String",
    "Boolean",
    "UUID",
];

/// Every name a view reaches for, read as the words it calls with a capital letter in front of a
/// bracket.
///
/// A reader would see the real tree; this is looking only for which components a view draws, which
/// is all that is needed to tell a mapping from a copy.
fn reaches_for(text: &str) -> BTreeSet<String> {
    let held: Vec<char> = text.chars().collect();
    let mut out = BTreeSet::new();
    let mut at = 0;
    while at < held.len() {
        if !held[at].is_ascii_uppercase() {
            at += 1;
            continue;
        }
        let start = at;
        while at < held.len() && (held[at].is_alphanumeric() || held[at] == '_') {
            at += 1;
        }
        if at < held.len() && held[at] == '(' && at - start > 1 {
            out.insert(held[start..at].iter().collect());
        }
    }
    out
}

/// Whether a file was written by Weft, which its own header says.
fn generated(text: &str) -> bool {
    text.lines()
        .take(4)
        .any(|line| line.contains("Generated by Weft"))
}

/// Every view a file declares with the lines that declaration owns, the first of them first — a
/// file is one file to convert, and the rest are what a duplication reading needs. A declaration
/// owns the lines from its own up to the next declaration's, which is enough to tell what it holds
/// without parsing the language twice.
///
/// A `.vue` file is a component by convention. Swift declares a `struct` conforming to `View`, and
/// Kotlin a `@Composable fun`. Anything else is a model, a service or a test, and is not UI.
fn view_names(file: &str, text: &str) -> Vec<(String, String)> {
    let stem = file.split('.').next().unwrap_or(file);
    let ending = file
        .rsplit_once('.')
        .map(|(_, end)| end)
        .unwrap_or_default();
    if ending.eq_ignore_ascii_case("vue") {
        // One file is one component, which is the whole of the convention.
        return if text.contains("<template") {
            vec![(stem.to_owned(), text.to_owned())]
        } else {
            Vec::new()
        };
    }
    if ending.eq_ignore_ascii_case("swift") {
        return every(
            text,
            r"struct ([A-Z][A-Za-z0-9]*)\s*(?:<[^>]*>)?\s*:\s*(?:[A-Za-z, ]*\b)?(?:View|WeftComponent)\b",
        );
    }
    if ending.eq_ignore_ascii_case("kt") && text.contains("@Composable") {
        return every(text, r"fun ([A-Z][A-Za-z0-9]*)\s*\(");
    }
    Vec::new()
}

/// Every name a pattern declares, in the order the file declares them, each once, with the lines
/// it owns: from its own line up to where the next declaration begins.
fn every(text: &str, pattern: &str) -> Vec<(String, String)> {
    let mut parts = pattern.split("([A-Z][A-Za-z0-9]*)");
    let Some(before) = parts.next() else {
        return Vec::new();
    };
    let after = parts.next().unwrap_or_default();
    let mut found: Vec<(String, usize)> = Vec::new();
    let mut at = 0usize;
    for line in text.lines() {
        let start = at;
        at += line.len() + 1;
        let line = line.trim_start();
        let Some(rest) = strip_literal(line, before) else {
            continue;
        };
        let name: String = rest
            .chars()
            .take_while(char::is_ascii_alphanumeric)
            .collect();
        if name.is_empty() || !name.starts_with(|c: char| c.is_ascii_uppercase()) {
            continue;
        }
        let tail = &rest[name.len()..];
        if matches_tail(tail, after) && !found.iter().any(|(held, _)| held == &name) {
            found.push((name, start));
        }
    }
    let ends: Vec<usize> = found
        .iter()
        .skip(1)
        .map(|(_, start)| *start)
        .chain(std::iter::once(text.len()))
        .collect();
    found
        .into_iter()
        .zip(ends)
        .map(|((name, start), end)| {
            let own = text.get(start..end).unwrap_or_default().to_owned();
            (name, own)
        })
        .collect()
}

/// The text after a literal prefix, where the line starts with one. Modifiers a declaration may
/// carry — `public`, `private`, `internal` — are stepped over first.
fn strip_literal<'a>(line: &'a str, prefix: &str) -> Option<&'a str> {
    let keyword = prefix.split_whitespace().next()?;
    let mut rest = line;
    for modifier in ["public ", "private ", "internal ", "fileprivate ", "open "] {
        rest = rest.strip_prefix(modifier).unwrap_or(rest);
    }
    let rest = rest.strip_prefix(keyword)?;
    Some(rest.trim_start())
}

/// Whether what follows a name is what the pattern expects, read loosely: a declaration's generics
/// and its conformances are noise for this purpose, and the one thing that matters is whether a
/// Swift `struct` conforms to `View` at all.
fn matches_tail(tail: &str, after: &str) -> bool {
    if after.contains("View") {
        // `ViewModifier` is not a view: it says what to do to one, and a type conforming to it
        // draws nothing of its own. Reading it as a view asks somebody to share an arrangement
        // that is not there.
        if tail.contains("ViewModifier") {
            return false;
        }
        return tail.contains(": View")
            || tail.contains(":View")
            || tail.contains("WeftComponent")
            || (tail.contains('<') && tail.contains("View"));
    }
    tail.trim_start().starts_with('(')
}

/// Whether any spelling in an alternation appears in the text.
fn matches(text: &str, pattern: &str) -> bool {
    pattern.split('|').any(|spelling| {
        let spelling = spelling.replace("\\{", "{");
        !spelling.is_empty() && text.contains(&spelling)
    })
}

/// Every file under a directory, in a stable order.
fn walk(directory: &Path, found: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(directory) else {
        return;
    };
    let mut paths: Vec<PathBuf> = entries.filter_map(Result::ok).map(|e| e.path()).collect();
    paths.sort();
    for path in paths {
        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or_default()
            .to_owned();
        // Nothing a build left behind, and nothing a package manager owns: a vendored dependency
        // is somebody else's UI and counting it says nothing about this codebase.
        if name.starts_with('.')
            || matches!(
                name.as_str(),
                "build" | "node_modules" | "target" | "Pods" | "DerivedData" | "dist" | "vendor"
            )
        {
            continue;
        }
        if path.is_dir() {
            walk(&path, found);
        } else {
            found.push(path);
        }
    }
}

/// Where the UI is, for a project that named none: the directories its targets write into, and any
/// sibling checkout that looks like a client.
fn guess(root: &Path) -> Vec<(PathBuf, String)> {
    let mut out = Vec::new();
    for name in ["ios", "android", "web", "app", "src", "Sources", "lib"] {
        let path = root.join(name);
        if path.is_dir() {
            out.push((path, name.to_owned()));
        }
    }
    out
}

/// The pairs that look like one thing called two things, which is the other direction of one name
/// one thing and the one no check can prove.
fn say_kinship(found: &Audit, every: bool) {
    let kin = found.called_two_things();
    if kin.is_empty() {
        return;
    }
    report::done("");
    report::done(&format!(
        "{} pairs look like one thing called two things:",
        kin.len()
    ));
    let shown = if every { kin.len() } else { 8 };
    for (name, other, words) in kin.iter().take(shown) {
        report::done(&format!(
            "  {name} and {other}  — both say {}",
            words.join(", ")
        ));
    }
    if kin.len() > shown {
        report::done(&format!(
            "  and {} more; `--every` names them all",
            kin.len() - shown
        ));
    }
}

/// What the audit found, said plainly: the shape of a codebase's UI, what is written twice, what
/// the platform keeps and what stopped the rest.
/// The views Weft can carry exactly as they stand, by name. A count of them is a number nobody can
/// act on: the whole point of saying four views are ready is being able to open those four, so the
/// next conversion is chosen from the audit rather than guessed at.
fn say_ready(found: &Audit, every: bool) {
    let ready = found.ready();
    if ready.is_empty() {
        return;
    }
    report::done("");
    report::done(&format!(
        "{} ready to carry as they stand, which is what `weft import` takes:",
        ready.len()
    ));
    let shown = if every { ready.len() } else { READY_SHOWN };
    let here = std::env::current_dir().ok();
    for path in ready.iter().take(shown) {
        // As a person would type it: a path resolved through the compiler's own directory reads
        // "weft/../android/..." and cannot be pasted anywhere.
        let said = here
            .as_ref()
            .and_then(|here| path.strip_prefix(here).ok())
            .unwrap_or(path);
        report::done(&format!("  {}", said.display()));
    }
    if ready.len() > shown {
        report::done(&format!(
            "  and {} more; `--every` names them all",
            ready.len() - shown
        ));
    }
}

fn say(found: &Audit, wanted: &[(PathBuf, String)], every: bool) {
    report::done(&format!(
        "{} files, {} of them views",
        found.files,
        found.total()
    ));
    for (directory, name) in wanted {
        let here: Vec<&View> = found
            .views
            .iter()
            .filter(|view| view.path.starts_with(directory))
            .collect();
        if here.is_empty() {
            continue;
        }
        let weft = here.iter().filter(|v| v.kind == Kind::Weft).count();
        report::done(&format!(
            "  {:<14} {:>4} views, {weft} already Weft",
            name,
            here.len()
        ));
    }

    report::done("");
    report::done(&format!(
        "  {:>4}  ready            arrangement over data, which Weft reads as it stands",
        found.of(Kind::Ready)
    ));
    report::done(&format!(
        "  {:>4}  the platform's   holds a canvas, a gesture, a camera, a player or text entry",
        found.of(Kind::Platform)
    ));
    report::done(&format!(
        "  {:>4}  to convert       the platform's own words, with nothing in the way",
        found.of(Kind::Native)
    ));
    report::done(&format!(
        "  {:>4}  not yet          a view Weft cannot read, with a reason below",
        found.of(Kind::Blocked)
    ));
    report::done(&format!(
        "  {:>4}  already Weft     written from a shared source",
        found.of(Kind::Weft)
    ));

    say_ready(found, every);

    let repeated = found.written_more_than_once();
    if !repeated.is_empty() {
        report::done("");
        report::done(&format!(
            "{} written more than once, which is what one source puts right:",
            repeated.len()
        ));
        let shown = if every { repeated.len() } else { 20 };
        for (name, roots) in repeated.iter().take(shown) {
            report::done(&format!("  {:<22} {}", name, roots.join(" ")));
        }
        if repeated.len() > shown {
            report::done(&format!(
                "  and {} more; `--every` names them all",
                repeated.len() - shown
            ));
        }
    }

    let kept = found.kept();
    if !kept.is_empty() {
        report::done("");
        report::done("what the platform keeps");
        for (what, count) in &kept {
            report::done(&format!("  {count:>4}  {what}"));
        }
    }

    say_kinship(found, every);

    let reasons = found.reasons();
    if !reasons.is_empty() {
        report::done("");
        report::done("what stopped the rest");
        for (code, count) in reasons.iter().take(8) {
            report::done(&format!("  {count:>4}  {code}  {}", code.title()));
        }
        // A count with no detail is a number nobody can act on. What a team plans against is the
        // shape of the refusal and which few things keep causing it, so one decision covers many
        // views rather than one.
        if every {
            for (code, _) in reasons.iter().take(8) {
                report::done("");
                report::done(&format!("{code}, by what caused it"));
                for (shape, count, named) in found.shapes(*code) {
                    report::done(&format!("  {count:>4}  {shape}"));
                    if !named.is_empty() {
                        report::done(&format!("        {}", named.join(", ")));
                    }
                }
            }
        }
    }
}

/// Read a codebase and say what its UI is.
pub fn run(
    root: &Path,
    directories: &[PathBuf],
    language: Option<String>,
    every: bool,
    color: Color,
) -> ExitCode {
    let language = match language.map(|name| name.parse::<Language>()) {
        Some(Ok(language)) => Some(language),
        Some(Err(error)) => {
            report::fail(&error.to_string(), "name a language, such as `vue`");
            return ExitCode::FAILURE;
        }
        None => None,
    };

    let wanted: Vec<(PathBuf, String)> = if directories.is_empty() {
        guess(root)
    } else {
        named(directories, root)
    };
    let missing: Vec<&(PathBuf, String)> =
        wanted.iter().filter(|(path, _)| !path.is_dir()).collect();
    if let Some((path, _)) = missing.first() {
        report::fail(
            &format!("{} is not a directory", path.display()),
            "name a directory holding UI, or none at all to look for it",
        );
        return ExitCode::FAILURE;
    }
    if wanted.is_empty() {
        report::fail(
            "nothing here looks like a client",
            "name the directories holding UI: `weft audit ios/Sources web/src`",
        );
        return ExitCode::FAILURE;
    }

    let found = audit(&wanted, language.as_ref());
    if found.total() == 0 {
        report::done(&format!("{} files, and no view among them", found.files));
        report::done("A view is a `struct … : View`, a `@Composable fun`, or a `.vue` component.");
        return ExitCode::SUCCESS;
    }

    say(&found, &wanted, every);
    let _ = color;
    report::done("");
    report::done("Run `weft explain <code>` for any of those, and `weft import` on a view that is");
    report::done("ready. A view the platform keeps stays where it is, named in `weft/adapters`.");
    ExitCode::SUCCESS
}

/// A message split into the words around what it refused and the thing it refused.
///
/// Weft names the thing in backticks, so what is left is the sentence a whole group of views
/// shares. A message naming nothing is its own shape.
fn shape_of(message: &str) -> (String, Option<String>) {
    let mut parts = message.splitn(3, '`');
    match (parts.next(), parts.next(), parts.next()) {
        (Some(before), Some(cause), Some(after)) => (
            format!("{}…{}", before.trim_end(), after.trim_end()),
            Some(cause.to_owned()),
        ),
        _ => (message.to_owned(), None),
    }
}

/// The words two names have in common, where they have enough of them to be worth reading as one
/// thing.
///
/// All of one name's words inside the other's is the clearest case — `AccountRow` inside
/// `GraphAccountRow` — and two words in common is the other — `ConversationMedia` in a screen and
/// in a viewer. Fewer than that is a coincidence of vocabulary, not a pair.
fn kinship(one: &str, other: &str) -> Vec<String> {
    let mine = words_of(one);
    let theirs = words_of(other);
    // A name with `Weft` in front of another is that one's adapter: the implementation a shared
    // component calls, which is the relationship working rather than two names for one thing.
    let adapter = |held: &[String], of: &[String]| {
        held.first().is_some_and(|first| first == "weft") && held[1..] == *of
    };
    if adapter(&mine, &theirs) || adapter(&theirs, &mine) {
        return Vec::new();
    }
    if mine.len() < 2 && theirs.len() < 2 {
        return Vec::new();
    }
    let common: Vec<String> = mine
        .iter()
        .filter(|word| theirs.contains(*word))
        .cloned()
        .collect();
    // One name standing whole inside another is the strongest sign there is: a screen and the thing
    // it holds, a sheet and the row it draws.
    let inside = common.len() == mine.len() || common.len() == theirs.len();
    if inside && !common.is_empty() {
        return common;
    }
    // Otherwise the shared words have to say what the thing *is*. Two settings screens for two
    // different things both say "settings" and both say "view", which named them a pair on a count
    // of two while saying nothing about either: a kind word is what everything in a codebase is, so
    // sharing one is not evidence of anything.
    let telling: Vec<String> = common.into_iter().filter(|word| !is_kind(word)).collect();
    if telling.len() >= 2 {
        return telling;
    }
    Vec::new()
}

/// Whether a word names what kind of thing something is rather than which thing it is.
///
/// Half the views in any codebase end in one of these, so two names sharing one are not two names
/// for one thing — they are two things of the same kind, which is the opposite of a duplicate.
fn is_kind(word: &str) -> bool {
    matches!(
        word,
        "view"
            | "screen"
            | "sheet"
            | "page"
            | "row"
            | "card"
            | "cell"
            | "tile"
            | "list"
            | "bar"
            | "button"
            | "dialog"
            | "overlay"
            | "panel"
            | "section"
            | "item"
            | "link"
            | "mark"
            | "control"
            | "field"
            | "box"
            | "group"
            | "menu"
            | "popup"
            | "modal"
            | "header"
            | "footer"
            | "content"
            | "container"
            | "wrapper"
            | "layout"
            | "settings"
    )
}

/// A name split into the words it is made of, which is where it is written in capitals.
fn words_of(name: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut held = String::new();
    for letter in name.chars() {
        if letter.is_ascii_uppercase() && !held.is_empty() {
            out.push(std::mem::take(&mut held));
        }
        held.push(letter.to_ascii_lowercase());
    }
    if !held.is_empty() {
        out.push(held);
    }
    out
}

/// Each directory given on the command line, as a full path and the name a reader knows it by.
///
/// The name is the directory's own, taken from the end of the path. Taken from the start, every
/// client named by full path was called `/`, because the first component of an absolute path is the
/// root — and with one name between them, nothing was ever written in more than one of them, so the
/// whole duplication report came back empty, which reads as good news.
fn named(directories: &[PathBuf], root: &Path) -> Vec<(PathBuf, String)> {
    directories
        .iter()
        .map(|directory| {
            let full = if directory.is_absolute() {
                directory.clone()
            } else {
                root.join(directory)
            };
            let name = full.file_name().map_or_else(
                || full.display().to_string(),
                |one| one.to_string_lossy().into_owned(),
            );
            (full, name)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A client named by its full path is still named after itself.
    #[test]
    fn a_client_given_by_full_path_is_named_after_its_own_directory() {
        let root = Path::new("/work/goss");
        let found = named(
            &[
                PathBuf::from("/work/goss/ios"),
                PathBuf::from("/work/goss/android"),
                PathBuf::from("web"),
            ],
            root,
        );
        let names: Vec<&str> = found.iter().map(|(_, name)| name.as_str()).collect();
        assert_eq!(names, ["ios", "android", "web"]);
        // Three clients, three names: a view in two of them is in two roots, which is the whole
        // basis of the duplication report.
        assert_eq!(found[2].0, root.join("web"));
    }

    /// A file declaring several views names them all, each owning its own lines. A client keeping a
    /// viewer beside a screen had the screen hidden from the duplication reading entirely, because
    /// the file was named for the first thing in it and judged by the whole of it.
    #[test]
    fn a_file_names_every_view_it_declares() {
        let text = concat!(
            "struct MediaViewer: View {\n",
            "    var body: some View { Color.black.gesture(DragGesture()) }\n",
            "}\n",
            "\n",
            "struct MediaScreen: View {\n",
            "    var body: some View { Text(\"hi\") }\n",
            "}\n",
        );
        let found = view_names("ConversationMedia.swift", text);
        let names: Vec<&str> = found.iter().map(|(name, _)| name.as_str()).collect();
        assert_eq!(names, ["MediaViewer", "MediaScreen"]);
        // Each owns its own lines, so what the platform keeps is read of the view that holds it
        // rather than of everything written beside it.
        assert!(found[0].1.contains("DragGesture"));
        assert!(!found[1].1.contains("DragGesture"));
    }

    /// One file is one component on the web, which is the whole of that convention.
    #[test]
    fn a_vue_file_is_named_after_itself() {
        let found = view_names("PersonCard.vue", "<template><div /></template>");
        let names: Vec<&str> = found.iter().map(|(name, _)| name.as_str()).collect();
        assert_eq!(names, ["PersonCard"]);
    }
}
