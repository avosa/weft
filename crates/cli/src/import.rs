//! `weft import`: turn a file an application already has into a Weft source.
//!
//! Importing is reading plus writing: the file is read with the reader its extension names, and
//! what comes back is written as a Weft source in whichever language the project authors in. A
//! file that does not read cleanly says exactly what stopped it, which is the same report
//! `weft audit` gives for a whole codebase.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use diag::{Code, Color, Diagnostic, Report, SourceFile};
use ir::Language;

use crate::report;

/// What an import was asked to do.
#[derive(Debug, Default, Clone)]
pub struct Options {
    /// Write the source in this language rather than the one the file is written in.
    pub as_language: Option<String>,
    /// Report what would be written without writing it.
    pub dry_run: bool,
    /// Write into this directory rather than the first the project lists.
    pub into: Option<PathBuf>,
    /// Say only what was written, because a caller is summarising many files itself.
    pub quiet: bool,
}

/// Import `path` into the project rooted at or above `root`.
///
/// A directory imports everything in it that reads cleanly, and says what stopped the rest, which
/// is how a team moves a codebase across rather than one file at a time.
pub fn run(root: &Path, path: &Path, color: Color, options: &Options) -> ExitCode {
    if path.is_dir() {
        return run_directory(root, path, color, options);
    }
    run_one(root, path, color, options)
}

/// Import every file in `directory` that reads cleanly.
fn run_directory(root: &Path, directory: &Path, color: Color, options: &Options) -> ExitCode {
    let here = [(directory.to_path_buf(), directory.display().to_string())];
    let audit = crate::audit::audit(&here, None);
    let ready = audit.ready();
    if ready.is_empty() {
        report::fail(
            &format!("nothing in {} reads cleanly yet", directory.display()),
            "run `weft audit` on it to see what stopped each file",
        );
        return ExitCode::FAILURE;
    }

    let one = Options {
        quiet: true,
        ..options.clone()
    };
    let mut imported = 0;
    for file in &ready {
        if run_one(root, file, color, &one) == ExitCode::SUCCESS {
            imported += 1;
        }
    }

    report::done("");
    report::done(&format!(
        "imported {imported} of the {} view{} in {}",
        audit.total(),
        if audit.total() == 1 { "" } else { "s" },
        directory.display()
    ));
    if audit.blocked() > 0 {
        report::done("");
        report::done("what stopped the rest");
        for (code, count) in audit.reasons() {
            report::done(&format!("  {count:>4}  {code}  {}", code.title()));
        }
    }
    report::done("");
    report::done("Next: `weft check`, then `weft build`.");
    if imported == ready.len() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

/// Import one file into the project rooted at or above `root`.
fn run_one(root: &Path, file: &Path, color: Color, options: &Options) -> ExitCode {
    let mut diagnostics = Report::new();
    let Some(project) = config::load(root, &registry::defaults(), &mut diagnostics) else {
        report::print(&diagnostics, color);
        return ExitCode::FAILURE;
    };

    let Ok(text) = std::fs::read_to_string(file) else {
        report::fail(
            &format!("{} cannot be read", file.display()),
            "name a file that exists",
        );
        return ExitCode::FAILURE;
    };
    diagnostics.add_source(SourceFile::new(file, &text));

    let built = registry::build();
    let name = file
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or_default();
    // An application's file is not named `.ui.swift`, so the extension alone names the reader.
    let Some(reader) = built.reader_for(name).or_else(|| {
        let extension = file.extension().and_then(|e| e.to_str())?;
        built.reader_for(&format!("ui.{extension}"))
    }) else {
        report::fail(
            &format!("nothing in this build reads {name}"),
            &format!(
                "this build reads {}",
                built
                    .languages()
                    .iter()
                    .map(ToString::to_string)
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
        );
        return ExitCode::FAILURE;
    };

    let Some(component) = reader.read(file, &text, &mut diagnostics) else {
        report::print(&diagnostics, color);
        report::fail(
            "this file is not in the Weft subset yet",
            "`weft explain` on a code above says what each rule asks for",
        );
        return ExitCode::FAILURE;
    };
    if report::print(&diagnostics, color) {
        return ExitCode::FAILURE;
    }

    let language = match target_language(&component, options.as_language.as_deref()) {
        Ok(language) => language,
        Err(message) => {
            report::fail(&message, "name a language, such as `vue`");
            return ExitCode::FAILURE;
        }
    };
    let Some(writer) = built.writer(&language) else {
        report::fail(
            &format!("nothing in this build writes {language}"),
            "name a language Weft writes",
        );
        return ExitCode::FAILURE;
    };
    let written = writer.write(&component);

    // An import that loses something is worse than one that fails, so the written source is read
    // back and compared before anything reaches the disk.
    if let Some(difference) = lost(&component, &written, &language, file) {
        report::print(&difference, color);
        report::fail(
            &format!(
                "{} would not survive being written as {language}",
                component.name
            ),
            "import it in the language it is written in, or open an issue with the component",
        );
        return ExitCode::FAILURE;
    }

    place(&project, &component, &written, &language, options)
}

/// Put the written source where the project keeps its components.
fn place(
    project: &config::Project,
    component: &ir::Component,
    written: &str,
    language: &Language,
    options: &Options,
) -> ExitCode {
    let extension = registry::build()
        .writer(language)
        .map_or("ui.txt", |writer| writer.extension())
        .to_owned();
    let directory = options.into.clone().unwrap_or_else(|| {
        project
            .config
            .project
            .components
            .first()
            .cloned()
            .unwrap_or_else(|| PathBuf::from("weft/components"))
    });
    let path = project
        .path(&directory)
        .join(format!("{}.{extension}", component.name));

    if options.dry_run {
        report::done(&format!("would write {}", path.display()));
        println!("{written}");
        return ExitCode::SUCCESS;
    }
    if path.exists() {
        report::fail(
            &format!("{} already exists", path.display()),
            "delete it, or import under another name",
        );
        return ExitCode::FAILURE;
    }
    if let Some(parent) = path.parent()
        && let Err(error) = std::fs::create_dir_all(parent)
    {
        report::fail(
            &format!("{} could not be created: {error}", parent.display()),
            "check the path in weft.config",
        );
        return ExitCode::FAILURE;
    }
    if let Err(error) = std::fs::write(&path, written) {
        report::fail(
            &format!("{} could not be written: {error}", path.display()),
            "check the path in weft.config",
        );
        return ExitCode::FAILURE;
    }

    report::done(&format!("wrote {}", path.display()));
    if options.quiet {
        return ExitCode::SUCCESS;
    }
    report::done("");
    report::done("Next: `weft check`, then `weft build`.");
    ExitCode::SUCCESS
}

/// The language the source is written in, which `--as` overrides.
fn target_language(component: &ir::Component, asked: Option<&str>) -> Result<Language, String> {
    match asked {
        Some(name) => name
            .parse::<Language>()
            .map_err(|error: ir::BadIdentifier| error.to_string()),
        None => Ok(component.language.clone()),
    }
}

/// What reading the written source back would lose, when anything would.
fn lost(
    component: &ir::Component,
    written: &str,
    language: &Language,
    file: &Path,
) -> Option<Report> {
    let built = registry::build();
    let reader = built.reader(language)?;
    let mut report = Report::new();
    let name = PathBuf::from(format!(
        "{}.{}",
        component.name,
        built
            .writer(language)
            .map_or("ui.txt", |writer| writer.extension())
    ));
    report.add_source(SourceFile::new(&name, written));
    let Some(again) = reader.read(&name, written, &mut report) else {
        return Some(report);
    };
    if conformance_shape(component) == conformance_shape(&again) {
        return None;
    }
    let mut difference = Report::new();
    difference.push(
        Diagnostic::error(Code::UnsupportedStatement)
            .message(format!(
                "`{}` says something different once written as {language}",
                component.name
            ))
            .at(file, diag::Span::ZERO, "read from here")
            .help("the languages do not all express this component"),
    );
    Some(difference)
}

/// A component with everything that is about its file rather than its content removed.
fn conformance_shape(component: &ir::Component) -> String {
    let mut value = serde_json::to_value(component).unwrap_or_default();
    strip(&mut value);
    serde_json::to_string_pretty(&value).unwrap_or_default()
}

/// Remove every span, and the fields naming the file rather than describing the component.
fn strip(value: &mut serde_json::Value) {
    match value {
        serde_json::Value::Object(map) => {
            map.remove("span");
            map.remove("source");
            map.remove("language");
            if let Some(serde_json::Value::Array(items)) = map.get_mut("attributes") {
                items.sort_by_key(|item| item["name"].as_str().unwrap_or_default().to_owned());
            }
            if let Some(serde_json::Value::Array(items)) = map.get_mut("handlers") {
                items.sort_by_key(|item| item["event"].as_str().unwrap_or_default().to_owned());
            }
            for (_, inner) in map.iter_mut() {
                strip(inner);
            }
        }
        serde_json::Value::Array(items) => {
            for item in items {
                strip(item);
            }
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A project with the configuration `weft init` writes, and nothing else.
    fn project() -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "weft-import-{}-{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("weft/components")).unwrap();
        std::fs::write(
            dir.join("weft.config"),
            "[project]\nname = \"test\"\ntargets = [\"ios\", \"web\"]\n",
        )
        .unwrap();
        dir
    }

    const SOURCE: &str = "
struct Card: WeftComponent {
  let title: String

  var body: some View {
    VStack(spacing: WeftSpace.md) {
      Text(title)
        .weftType(WeftType.headline)
    }
  }
}
";

    #[test]
    fn imports_an_application_file_under_its_own_name() {
        let dir = project();
        let file = dir.join("Card.swift");
        std::fs::write(&file, SOURCE).unwrap();

        let code = run(&dir, &file, Color::Never, &Options::default());
        assert_eq!(code, ExitCode::SUCCESS);

        let written = std::fs::read_to_string(dir.join("weft/components/Card.ui.swift")).unwrap();
        assert!(written.contains("struct Card: WeftComponent"), "{written}");
        assert!(
            written.contains(".weftType(WeftType.headline)"),
            "{written}"
        );
    }

    #[test]
    fn imports_into_another_language_on_request() {
        let dir = project();
        let file = dir.join("Card.swift");
        std::fs::write(&file, SOURCE).unwrap();

        let options = Options {
            as_language: Some("vue".to_owned()),
            ..Options::default()
        };
        assert_eq!(run(&dir, &file, Color::Never, &options), ExitCode::SUCCESS);

        let written = std::fs::read_to_string(dir.join("weft/components/Card.ui.vue")).unwrap();
        assert!(
            written.contains("defineProps<{ title: string }>"),
            "{written}"
        );
        assert!(written.contains(":type=\"type.headline\""), "{written}");
    }

    #[test]
    fn a_dry_run_writes_nothing() {
        let dir = project();
        let file = dir.join("Card.swift");
        std::fs::write(&file, SOURCE).unwrap();

        let options = Options {
            dry_run: true,
            ..Options::default()
        };
        assert_eq!(run(&dir, &file, Color::Never, &options), ExitCode::SUCCESS);
        assert!(!dir.join("weft/components/Card.ui.swift").exists());
    }

    #[test]
    fn a_file_outside_the_subset_is_refused() {
        let dir = project();
        let file = dir.join("Card.swift");
        std::fs::write(&file, "struct Card { var body: some View { EmptyView() } }").unwrap();
        assert_eq!(
            run(&dir, &file, Color::Never, &Options::default()),
            ExitCode::FAILURE
        );
        assert!(!dir.join("weft/components/Card.ui.swift").exists());
    }

    #[test]
    fn a_whole_number_crosses_into_a_template() {
        let dir = project();
        let file = dir.join("Card.swift");
        // TypeScript has one number type, so a count says which it means: `Whole`, which the
        // generated support declares as a `number` and a phone reads back as an `Int`.
        std::fs::write(
            &file,
            "
struct Card: WeftComponent {
  let count: Int

  var body: some View {
    Text(count)
      .weftType(WeftType.body)
  }
}
",
        )
        .unwrap();

        let options = Options {
            as_language: Some("vue".to_owned()),
            ..Options::default()
        };
        assert_eq!(run(&dir, &file, Color::Never, &options), ExitCode::SUCCESS);
        let written = std::fs::read_to_string(dir.join("weft/components/Card.ui.vue")).unwrap();
        assert!(written.contains("count: Whole"), "{written}");
        std::fs::remove_file(dir.join("weft/components/Card.ui.vue")).unwrap();
        // In its own language it imports cleanly.
        assert_eq!(
            run(&dir, &file, Color::Never, &Options::default()),
            ExitCode::SUCCESS
        );
    }

    #[test]
    fn a_directory_imports_what_reads_cleanly_and_says_what_did_not() {
        let dir = project();
        let from = dir.join("app");
        std::fs::create_dir_all(&from).unwrap();
        std::fs::write(from.join("Card.swift"), SOURCE).unwrap();
        std::fs::write(
            from.join("Other.swift"),
            "struct Other: View { var body: some View { Text(\"x\") } }",
        )
        .unwrap();

        assert_eq!(
            run(&dir, &from, Color::Never, &Options::default()),
            ExitCode::SUCCESS
        );
        assert!(dir.join("weft/components/Card.ui.swift").exists());
        // The one that is not a Weft component is left where it was.
        assert!(!dir.join("weft/components/Other.ui.swift").exists());
    }

    #[test]
    fn a_directory_with_nothing_readable_says_to_audit_it() {
        let dir = project();
        let from = dir.join("app");
        std::fs::create_dir_all(&from).unwrap();
        std::fs::write(from.join("notes.txt"), "nothing").unwrap();
        assert_eq!(
            run(&dir, &from, Color::Never, &Options::default()),
            ExitCode::FAILURE
        );
    }
}
