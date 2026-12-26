//! What the playground sends, and what it gets back.

use std::path::{Path, PathBuf};

use config::Config;
use diag::{Color, Report, Severity};
use ir::Target;
use plugin::{Context, SupportContext};
use serde::{Deserialize, Serialize};
use tokens::{Layer, TokenSet};

/// The Weft release this build is.
pub const WEFT_VERSION: &str = env!("CARGO_PKG_VERSION");

/// What the page sends.
#[derive(Debug, Deserialize)]
#[serde(default)]
pub struct Request {
    /// The component's file name, which gives it its name.
    pub name: String,
    /// The component's source.
    pub source: String,
    /// The base token file, as DTCG JSON.
    pub tokens: String,
    /// The dark token layer, as DTCG JSON.
    pub tokens_dark: String,
    /// The adapter file, as TOML.
    pub adapters: String,
    /// The oldest iOS release to generate for.
    pub ios_min: String,
}

impl Default for Request {
    fn default() -> Self {
        Self {
            name: "Card.ui.vue".to_owned(),
            source: String::new(),
            tokens: String::new(),
            tokens_dark: String::new(),
            adapters: String::new(),
            ios_min: "17".to_owned(),
        }
    }
}

/// One generated file.
#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct File {
    /// Where it would be written, relative to the target's output directory.
    pub path: String,
    /// What it holds.
    pub text: String,
}

/// One target's output.
#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct Output {
    /// Which target.
    pub target: String,
    /// What a reader should call it.
    pub describe: String,
    /// The component's own file, first, then anything the project needs once.
    pub files: Vec<File>,
}

/// One diagnostic, flattened for the page.
#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct Problem {
    /// Error, warning or note.
    pub severity: String,
    /// The stable code.
    pub code: String,
    /// The headline.
    pub message: String,
    /// The fix, where there is one.
    pub help: Option<String>,
    /// The one-based line the headline points at.
    pub line: u32,
    /// The one-based column.
    pub column: u32,
    /// The long form `weft explain` prints.
    pub explain: String,
}

/// What the page gets back.
#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct Answer {
    /// The Weft release that answered.
    pub weft: String,
    /// The IR schema version.
    pub ir: u32,
    /// Every target's output, in the order Weft reports them.
    pub outputs: Vec<Output>,
    /// Every diagnostic, in the order they were reported.
    pub problems: Vec<Problem>,
    /// The intermediate representation, which is the contract an emitter reads.
    pub document: String,
    /// Whether anything stopped the compile.
    pub failed: bool,
}

/// Read, check and emit, without touching a file system.
pub fn compile(request: &Request) -> Answer {
    let path = PathBuf::from(&request.name);
    let mut report = Report::new();

    // The same readers and emitters the command line carries, so the page cannot drift from it.
    let registry = registry::build();

    let tokens = token_set(request, &mut report);
    let adapters = adapter_set(request, &mut report);
    let config = configure(request);

    let reader = registry.reader_for(&request.name);
    if reader.is_none() {
        report.push(
            diag::Diagnostic::error(diag::Code::SyntaxError)
                .message(format!("nothing in this build reads {}", request.name))
                .at(&path, diag::Span::ZERO, "here")
                .help(format!(
                    "name the file `.ui.vue`, `.ui.swift` or `.ui.kt`; this build reads {}",
                    registry
                        .languages()
                        .iter()
                        .map(ToString::to_string)
                        .collect::<Vec<_>>()
                        .join(", ")
                )),
        );
    }
    let component = reader.and_then(|reader| reader.read(&path, &request.source, &mut report));
    let mut outputs = Vec::new();
    let mut document = String::new();

    if let Some(mut component) = component {
        // The page holds one component, so it has no siblings to use.
        let checked = pass::run(&mut component, &adapters, &tokens, &[], &mut report);
        document = ir::Document::new(WEFT_VERSION, component.clone()).to_json();
        if checked {
            for target in Target::builtin() {
                let Some(emitter) = registry.emitter(&target) else {
                    continue;
                };
                let mut files = Vec::new();

                let context = Context {
                    component: &component,
                    config: &config,
                    tokens: &tokens,
                    adapters: &adapters,
                    siblings: &[],
                    weft_version: WEFT_VERSION,
                };
                match emitter.emit(&context) {
                    Ok(written) => files.extend(written.into_iter().map(into_file)),
                    Err(problems) => report.extend(problems),
                }

                let support = SupportContext {
                    config: &config,
                    tokens: &tokens,
                    adapters: &adapters,
                    capabilities: &pass::Capabilities::new(),
                    components: std::slice::from_ref(&component),
                    weft_version: WEFT_VERSION,
                };
                match emitter.emit_support(&support) {
                    Ok(written) => files.extend(written.into_iter().map(into_file)),
                    Err(problems) => report.extend(problems),
                }

                outputs.push(Output {
                    target: target.to_string(),
                    describe: emitter.describe(),
                    files,
                });
            }
        }
    }

    Answer {
        weft: WEFT_VERSION.to_owned(),
        ir: ir::IR_VERSION,
        outputs,
        problems: problems(&report),
        document,
        failed: report.has_errors(),
    }
}

/// A generated file as the page reads it.
fn into_file(generated: plugin::Generated) -> File {
    File {
        path: generated.path.display().to_string(),
        text: generated.text,
    }
}

/// The tokens the request carries, with a usable default when it carries none.
fn token_set(request: &Request, report: &mut Report) -> TokenSet {
    let mut set = TokenSet::new();
    let mut problems = Vec::new();
    let base = if request.tokens.trim().is_empty() {
        DEFAULT_TOKENS
    } else {
        &request.tokens
    };
    set.absorb(&Layer::base("weft/tokens.json"), base, &mut problems);
    let dark = if request.tokens_dark.trim().is_empty() {
        DEFAULT_DARK
    } else {
        &request.tokens_dark
    };
    set.absorb(
        &Layer {
            file: PathBuf::from("weft/tokens.dark.json"),
            theme: ir::Theme::Dark,
            width: None,
        },
        dark,
        &mut problems,
    );
    report.extend(problems);
    set
}

/// The adapters the request carries, if any.
fn adapter_set(request: &Request, report: &mut Report) -> pass::Adapters {
    let mut adapters = pass::Adapters::new();
    if request.adapters.trim().is_empty() {
        return adapters;
    }
    let problems = adapters.absorb(
        Path::new("weft/adapters/playground.toml"),
        &request.adapters,
        &Target::builtin(),
    );
    report.extend(problems);
    adapters
}

/// The configuration the playground generates against.
fn configure(request: &Request) -> Config {
    let mut config = Config::default();
    if let Ok(version) = request.ios_min.parse::<config::Version>() {
        config.targets.set("ios_min", version.to_string());
    }
    config
}

/// Every diagnostic, flattened, with its line and column resolved.
fn problems(report: &Report) -> Vec<Problem> {
    report
        .diagnostics()
        .iter()
        .map(|diagnostic| {
            let (line, column) = diagnostic
                .primary
                .as_ref()
                .and_then(|label| {
                    report
                        .sources()
                        .get(&label.file)
                        .map(|file| file.line_col(label.span.start))
                })
                .map_or((0, 0), |at| (at.line, at.column));
            Problem {
                severity: match diagnostic.severity {
                    Severity::Error => "error",
                    Severity::Warning => "warning",
                    Severity::Note => "note",
                }
                .to_owned(),
                code: diagnostic.code.to_string(),
                message: diagnostic.message.clone(),
                help: diagnostic.help.clone(),
                line,
                column,
                explain: diag::explain(diagnostic.code, Color::Never, false),
            }
        })
        .collect()
}

/// The tokens the playground starts from.
pub const DEFAULT_TOKENS: &str = r##"{
  "color": {
    "$type": "color",
    "surface": { "$value": "#ffffff" },
    "ink": { "$value": "#1c1c1e" },
    "inkMuted": { "$value": "#6c6c70" },
    "accent": { "$value": "#0a84ff" }
  },
  "space": {
    "$type": "dimension",
    "sm": { "$value": "8px" },
    "md": { "$value": "12px" },
    "lg": { "$value": "20px" }
  },
  "radius": { "$type": "dimension", "md": { "$value": "12px" } },
  "type": {
    "$type": "typography",
    "headline": { "$value": { "fontSize": "17px", "fontWeight": "semibold", "lineHeight": 1.3 } },
    "body": { "$value": { "fontSize": "17px", "lineHeight": 1.4 } }
  }
}"##;

/// The dark layer the playground starts from.
pub const DEFAULT_DARK: &str = r##"{
  "color": {
    "$type": "color",
    "surface": { "$value": "#000000" },
    "ink": { "$value": "#f2f2f7" },
    "inkMuted": { "$value": "#98989f" },
    "accent": { "$value": "#0a84ff" }
  }
}"##;

#[cfg(test)]
mod tests {
    use super::*;

    const CARD: &str = r#"
<script setup lang="ts">
const props = defineProps<{ title: string }>()
const emit = defineEmits<{ open: [] }>()
</script>

<template>
  <VStack :spacing="space.md" :background="color.surface">
    <Text :type="type.body" :foreground="color.ink">{{ title }}</Text>
    <Button a11y-label="Open" @tap="emit('open')"><Text>Open</Text></Button>
  </VStack>
</template>
"#;

    fn request(source: &str) -> Request {
        Request {
            source: source.to_owned(),
            ..Request::default()
        }
    }

    #[test]
    fn one_component_comes_back_as_three_outputs() {
        let answer = compile(&request(CARD));
        assert!(!answer.failed, "{:?}", answer.problems);
        assert_eq!(answer.outputs.len(), 3);
        let targets: Vec<&str> = answer
            .outputs
            .iter()
            .map(|output| output.target.as_str())
            .collect();
        assert_eq!(targets, vec!["ios", "android", "web"]);
        for output in &answer.outputs {
            assert!(!output.files.is_empty(), "{} wrote nothing", output.target);
            assert!(
                output.files[0].text.contains("Generated by Weft"),
                "{:?}",
                output.files[0]
            );
        }
    }

    #[test]
    fn the_component_file_comes_first_in_every_output() {
        let answer = compile(&request(CARD));
        for output in &answer.outputs {
            assert!(
                output.files[0].path.starts_with("Card"),
                "{:?}",
                output.files[0].path
            );
        }
    }

    #[test]
    fn the_ir_travels_with_the_answer() {
        let answer = compile(&request(CARD));
        assert!(
            answer.document.contains("\"ir_version\""),
            "{}",
            answer.document
        );
        assert!(answer.document.contains("\"Card\""), "{}", answer.document);
        assert_eq!(answer.ir, ir::IR_VERSION);
    }

    #[test]
    fn a_problem_carries_its_line_its_help_and_its_long_form() {
        let answer = compile(&request(
            "<script setup lang=\"ts\"></script>\n<template><div /></template>",
        ));
        assert!(answer.failed);
        let first = &answer.problems[0];
        assert_eq!(first.code, "E0200");
        assert_eq!(first.severity, "error");
        assert_eq!(first.line, 2);
        assert!(
            first.help.as_deref().unwrap().contains("HStack"),
            "{first:?}"
        );
        assert!(first.explain.contains("E0200"), "{first:?}");
        assert_eq!(answer.outputs.len(), 0);
    }

    #[test]
    fn an_empty_source_reports_rather_than_panicking() {
        let answer = compile(&request(""));
        assert!(answer.failed);
        assert_ne!(answer.problems.len(), 0, "nothing was reported");
    }

    #[test]
    fn the_tokens_a_request_carries_are_the_ones_used() {
        let mut request = request(CARD);
        request.tokens = r##"{ "space": { "$type": "dimension", "md": { "$value": "99px" } },
             "color": { "$type": "color", "surface": { "$value": "#ff0000" },
                        "ink": { "$value": "#000000" } },
             "type": { "$type": "typography", "body": { "$value": { "fontSize": "17px" } } } }"##
            .to_owned();
        let answer = compile(&request);
        assert!(!answer.failed, "{:?}", answer.problems);
        let tokens = answer
            .outputs
            .iter()
            .find(|output| output.target == "ios")
            .and_then(|output| {
                output
                    .files
                    .iter()
                    .find(|file| file.path.contains("Tokens"))
            })
            .expect("no token file");
        assert!(tokens.text.contains("md: CGFloat = 99"), "{}", tokens.text);
    }

    #[test]
    fn an_adapter_a_request_carries_is_honoured() {
        let mut request = request(
            "<script setup lang=\"ts\">\nconst props = defineProps<{ url: string }>()\n</script>\n\
             <template><Avatar :url=\"url\" /></template>",
        );
        request.adapters =
            "[Avatar]\nkind = \"brand\"\nios = \"GossAvatar\"\nandroid = \"GossAvatar\"\n\
             web = \"GAvatar\"\n"
                .to_owned();
        let answer = compile(&request);
        assert!(!answer.failed, "{:?}", answer.problems);
        let swift = &answer.outputs[0].files[0].text;
        assert!(swift.contains("GossAvatar(url: url)"), "{swift}");
    }

    #[test]
    fn the_declared_minimum_reaches_the_emitter() {
        let mut request = request(CARD);
        request.ios_min = "16".to_owned();
        let answer = compile(&request);
        let swift = &answer.outputs[0].files[0].text;
        // Below iOS 17 the preview macro is unavailable, so the older provider is written.
        assert!(swift.contains("PreviewProvider"), "{swift}");
    }

    const CARD_SWIFT: &str = "
struct Card: WeftComponent {
  let title: String
  var onOpen: () -> Void = {}

  var body: some View {
    VStack(spacing: WeftSpace.md) {
      Text(title)
        .weftType(WeftType.body)
        .foregroundStyle(WeftColor.ink)
      Button(action: onOpen, label: {
        Text(\"Open\")
      })
        .accessibilityLabel(\"Open\")
    }
      .background(WeftColor.surface)
  }
}
";

    const CARD_KOTLIN: &str = "
@Composable
fun Card(
    title: String,
    onOpen: () -> Unit = {},
) {
    Column(
        modifier = Modifier.background(WeftColor.surface),
        verticalArrangement = Arrangement.spacedBy(WeftSpace.md),
    ) {
        Text(title, style = WeftType.body, color = WeftColor.ink)
        Button(
            onClick = { onOpen() },
            modifier = Modifier.semantics { contentDescription = \"Open\" },
        ) {
            Text(\"Open\")
        }
    }
}
";

    #[test]
    fn the_page_compiles_every_language_this_build_reads() {
        let reads = |language: &str| {
            registry::build()
                .languages()
                .iter()
                .any(|known| known.as_str() == language)
        };
        for (language, name, source) in [
            ("vue", "Card.ui.vue", CARD),
            ("swift", "Card.ui.swift", CARD_SWIFT),
            ("compose", "Card.ui.kt", CARD_KOTLIN),
        ] {
            if !reads(language) {
                continue;
            }
            let answer = compile(&Request {
                name: name.to_owned(),
                source: source.to_owned(),
                ..request(source)
            });
            assert!(!answer.failed, "{name}: {:?}", answer.problems);
            assert_eq!(answer.outputs.len(), 3, "{name} writes every target");
        }
    }

    #[test]
    fn a_name_nothing_reads_says_what_the_page_reads() {
        let answer = compile(&Request {
            name: "Card.txt".to_owned(),
            ..request(CARD)
        });
        assert!(answer.failed);
        let said = answer
            .problems
            .iter()
            .any(|problem| problem.help.as_deref().unwrap_or_default().contains("vue"));
        assert!(said, "{:?}", answer.problems);
    }
}
