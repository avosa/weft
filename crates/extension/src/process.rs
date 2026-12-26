//! Running an extension, and holding it to the protocol.

use std::io::Write as _;
use std::path::PathBuf;
use std::process::{Command, Stdio};

use diag::{Code, Diagnostic};
use ir::Target;
use plugin::{Context, Emitter, Generated, SupportContext};

use crate::protocol::{Describe, Emit, Emitted, PROTOCOL, Problem, Request, Response};

/// An extension as a project declares it: a command, and where to run it.
#[derive(Clone, Debug)]
pub struct External {
    /// The command to run, as written in the configuration.
    pub command: String,
    /// Arguments to pass before Weft's own.
    pub arguments: Vec<String>,
    /// The directory to run it in, which is the project root.
    pub root: PathBuf,
}

impl External {
    /// Ask the extension what it is, which is how it enters a build.
    ///
    /// # Errors
    ///
    /// Returns a diagnostic when the command cannot be run, answers nothing Weft understands, or
    /// speaks a protocol this release does not.
    pub fn describe(&self) -> Result<Spawned, Diagnostic> {
        let request = Request::Describe { protocol: PROTOCOL };
        let described: Describe = match self.ask(&request)? {
            Response::Describe(described) => described,
            Response::Problem(problem) => return Err(self.refused(&problem)),
            Response::Emitted(_) => {
                return Err(self.broke("answered a description with files"));
            }
        };
        if described.protocol != PROTOCOL {
            return Err(self
                .broke(&format!(
                    "speaks protocol {} and this Weft speaks {PROTOCOL}",
                    described.protocol
                ))
                .help("upgrade the extension, or use the Weft release it was built for"));
        }
        let target: Target = described
            .target
            .parse()
            .map_err(|error: ir::BadIdentifier| {
                self.broke(&format!("named the target `{}`", described.target))
                    .help(error.to_string())
            })?;
        Ok(Spawned {
            external: self.clone(),
            target,
            described,
        })
    }

    /// Run the command with one request and read one answer.
    fn ask(&self, request: &Request) -> Result<Response, Diagnostic> {
        let body = serde_json::to_vec(request)
            .map_err(|error| self.broke(&format!("could not be asked: {error}")))?;
        let mut child = Command::new(&self.command)
            .args(&self.arguments)
            .current_dir(&self.root)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|error| {
                self.broke(&format!("could not be run: {error}"))
                    .help("check the command is on PATH, or give an absolute path")
            })?;
        if let Some(mut stdin) = child.stdin.take() {
            // A command that reads nothing closes its input, which is not a failure: whatever it
            // answers is what matters.
            let _ = stdin.write_all(&body);
            let _ = stdin.write_all(b"\n");
        }
        let output = child
            .wait_with_output()
            .map_err(|error| self.broke(&format!("could not be waited for: {error}")))?;
        if !output.status.success() {
            let said = String::from_utf8_lossy(&output.stderr);
            let said = said.trim();
            let diagnostic = self.broke(&format!("exited with {}", output.status));
            return Err(if said.is_empty() {
                diagnostic
            } else {
                diagnostic.help(said.to_owned())
            });
        }
        serde_json::from_slice(&output.stdout).map_err(|error| {
            let said = String::from_utf8_lossy(&output.stdout);
            self.broke(&format!("answered something Weft cannot read: {error}"))
                .help(said.chars().take(200).collect::<String>())
        })
    }

    fn broke(&self, what: &str) -> Diagnostic {
        Diagnostic::error(Code::ExtensionFailed)
            .message(format!("the extension `{}` {what}", self.command))
    }

    fn refused(&self, problem: &Problem) -> Diagnostic {
        let diagnostic = self.broke(&format!("refused: {}", problem.problem));
        if problem.help.is_empty() {
            diagnostic
        } else {
            diagnostic.help(problem.help.clone())
        }
    }
}

/// An extension that has said what it is, behind the trait every emitter implements.
///
/// From here nothing in a build knows it is not compiled in: it is asked for files the same way,
/// and what it answers is written the same way.
pub struct Spawned {
    external: External,
    target: Target,
    described: Describe,
}

impl Spawned {
    /// What it said it is.
    pub fn described(&self) -> &Describe {
        &self.described
    }

    fn files(&self, request: &Request) -> Result<Vec<Generated>, Vec<Diagnostic>> {
        match self.external.ask(request) {
            Ok(Response::Emitted(Emitted { protocol, files })) if protocol == PROTOCOL => Ok(files
                .into_iter()
                .map(|file| Generated::new(file.path, file.text))
                .collect()),
            Ok(Response::Emitted(Emitted { protocol, .. })) => Err(vec![self.external.broke(
                &format!("answered in protocol {protocol} and this Weft speaks {PROTOCOL}"),
            )]),
            Ok(Response::Problem(problem)) => Err(vec![self.external.refused(&problem)]),
            Ok(Response::Describe(_)) => Err(vec![
                self.external.broke("answered files with a description"),
            ]),
            Err(diagnostic) => Err(vec![diagnostic]),
        }
    }

    fn given(
        component: Option<&ir::Component>,
        siblings: &[ir::Component],
        tokens: &tokens::TokenSet,
        config: &config::Config,
        weft_version: &str,
    ) -> Emit {
        Emit {
            component: component.cloned(),
            siblings: siblings.to_vec(),
            tokens: crate::protocol::tokens(tokens),
            adapters: serde_json::Value::Null,
            config: serde_json::to_value(config).unwrap_or(serde_json::Value::Null),
            weft_version: weft_version.to_owned(),
            ir_version: ir::IR_VERSION,
        }
    }
}

impl Emitter for Spawned {
    fn target(&self) -> Target {
        self.target.clone()
    }

    fn extension(&self) -> &str {
        &self.described.file_extension
    }

    fn min_touch_target(&self) -> f32 {
        self.described.min_touch_target.unwrap_or(44.0)
    }

    fn output_under(&self) -> &'static str {
        // A declared path is the extension's own string, which outlives nothing; a build reads it
        // from `described()` instead, where it is not tied to a static lifetime.
        ""
    }

    fn describe(&self) -> String {
        if self.described.describes.is_empty() {
            format!("{} source", self.target)
        } else {
            self.described.describes.clone()
        }
    }

    fn emit(&self, context: &Context<'_>) -> Result<Vec<Generated>, Vec<Diagnostic>> {
        let emit = Self::given(
            Some(context.component),
            context.siblings,
            context.tokens,
            context.config,
            context.weft_version,
        );
        self.files(&Request::Emit {
            protocol: PROTOCOL,
            emit: Box::new(emit),
        })
    }

    fn emit_support(
        &self,
        context: &SupportContext<'_>,
    ) -> Result<Vec<Generated>, Vec<Diagnostic>> {
        let emit = Self::given(
            None,
            context.components,
            context.tokens,
            context.config,
            context.weft_version,
        );
        self.files(&Request::EmitSupport {
            protocol: PROTOCOL,
            emit: Box::new(emit),
        })
    }
}
