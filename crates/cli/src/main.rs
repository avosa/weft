//! The `weft` command line.

mod audit;
mod build;
mod check;
mod compare;
mod contract;
mod describe;
mod dev;
mod dialect;
mod doctor;
mod import;
mod init;
mod inspect;
mod integrate;
mod lsp;
mod manage;
mod ownership;
mod pack;
mod render;
mod report;
mod report_card;
mod simulate;
mod targets;
mod upgrade;

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::{Parser, Subcommand, ValueEnum};
use diag::{Code, Color};

/// The Weft release this binary is.
pub const WEFT_VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Parser)]
#[command(
    name = "weft",
    version,
    about = "Compile one shared component into SwiftUI, Compose and Vue.",
    long_about = "Weft reads a component written in Vue, SwiftUI or Compose and writes the \
                  other two as ordinary native source code. Nothing extra runs inside your apps.",
    disable_help_subcommand = true
)]
struct Cli {
    /// The directory to work from. Weft looks here and in every parent for weft.config.
    #[arg(long, global = true, value_name = "DIR")]
    root: Option<PathBuf>,

    /// When to colour the output.
    #[arg(long, global = true, value_enum, default_value_t = ColorArg::Auto)]
    color: ColorArg,

    #[command(subcommand)]
    command: Command,
}

#[derive(Clone, Copy, Debug, ValueEnum)]
enum ColorArg {
    /// Colour when writing to a terminal.
    Auto,
    /// Always colour.
    Always,
    /// Never colour.
    Never,
}

impl From<ColorArg> for Color {
    fn from(arg: ColorArg) -> Self {
        match arg {
            ColorArg::Auto => Self::Auto,
            ColorArg::Always => Self::Always,
            ColorArg::Never => Self::Never,
        }
    }
}

#[derive(Subcommand)]
enum Command {
    /// Explain a diagnostic in full, such as `weft explain E0200`.
    Explain {
        /// The code, with or without its leading E.
        #[arg(required_unless_present = "list")]
        code: Option<String>,

        /// List every diagnostic Weft can report, one per line.
        #[arg(long)]
        list: bool,
    },
    /// Write the one file Weft needs, and a component to start from.
    Init {
        /// Write over what is already there.
        #[arg(long)]
        force: bool,

        /// The language to write the starting component in. Vue by default.
        #[arg(long = "language")]
        language: Option<String>,
    },
    /// Read every component and run every rule, writing nothing.
    Check,
    /// Read an existing codebase and say what its UI is: what Weft could carry, what the platform
    /// keeps, and what is written in more than one client. Changes nothing.
    Audit {
        /// The directories holding UI. Left out, the ones a client usually sits in are looked for.
        directories: Vec<PathBuf>,

        /// Only look at files one language claims.
        #[arg(long)]
        language: Option<String>,

        /// Name every view written in more than one client, rather than the first twenty.
        #[arg(long)]
        every: bool,
    },
    /// Watch the sources and regenerate as they change.
    Dev {
        /// Generate once and return, which is what a test does.
        #[arg(long)]
        once: bool,
    },
    /// Generate every target's source.
    Build {
        /// Also write the intermediate representation, which another tool can read.
        #[arg(long)]
        ir: bool,

        /// Report what would be written without writing it.
        #[arg(long)]
        dry_run: bool,

        /// Fail when anything on disk is not what this Weft would write.
        #[arg(long)]
        check: bool,

        /// Generate only this target. Repeat for more than one.
        #[arg(long = "target", value_name = "ID")]
        targets: Vec<String>,

        /// Write into this directory rather than where the configuration says. One target only.
        #[arg(long, value_name = "DIR")]
        out: Option<PathBuf>,
    },
    /// Put Weft into an application that already exists, in one command.
    Integrate {
        /// Print every change without making any of them.
        #[arg(long)]
        plan: bool,
    },
    /// Describe the project: what it reads, what it writes, and who owns each generated file.
    Project {
        #[command(subcommand)]
        command: ProjectCommand,
    },
    /// Check the project's toolchain versions against what this Weft release generates for.
    Doctor,
    /// Draw every component against the render pinned for it, so a moved pixel is blessed on purpose.
    Compare {
        /// One component's name; every component when left out.
        component: Option<String>,

        /// Write the pins rather than comparing against them.
        #[arg(long)]
        bless: bool,

        /// Where the pins live; `renders` under the project otherwise.
        #[arg(long, value_name = "DIR")]
        out: Option<PathBuf>,
    },
    /// Write what this project can show for itself: every gate, where it stands, and the
    /// evidence behind it, as JSON.
    Report {
        /// Where to write it; standard output otherwise.
        #[arg(long, value_name = "FILE")]
        out: Option<PathBuf>,

        /// Write what the design says a token is, for a harness to hold a device to, rather
        /// than the card itself.
        #[arg(long, value_name = "FILE")]
        expected: Option<PathBuf>,

        /// Write what the solver says every component comes out as at every cell, for a
        /// harness that measures the same component on a device.
        #[arg(long, value_name = "FILE")]
        geometry: Option<PathBuf>,

        /// Write the stand-in every prop is given, so a harness mounts a component with what
        /// the solver drew it with.
        #[arg(long, value_name = "FILE")]
        fixtures: Option<PathBuf>,
    },
    /// Write what a component promises — its geometry, spacing, colours, states, motion,
    /// interaction, accessibility and the widths it adapts at — as JSON.
    Contract {
        /// The component's name. Every component when it is left out.
        component: Option<String>,

        /// Also resolve and place each one at every cell, so the contract says what the
        /// component does as well as what it promises.
        #[arg(long)]
        measured: bool,

        /// Where to write it; standard output otherwise.
        #[arg(long, value_name = "FILE")]
        out: Option<PathBuf>,
    },
    /// Write one component as the development preview resolves and places it, as JSON.
    Inspect {
        /// The component's name.
        component: String,

        /// The width to resolve at, in points.
        #[arg(long, default_value_t = 390.0)]
        width: f64,

        /// The height to resolve within, in points.
        #[arg(long, default_value_t = 844.0)]
        height: f64,

        /// The appearance: light, dark, light-contrast or dark-contrast.
        #[arg(long, default_value = "light")]
        theme: String,

        /// Where to write the JSON; standard output otherwise.
        #[arg(long, value_name = "FILE")]
        out: Option<PathBuf>,
    },
    /// Drive every component through its states and its motion, and say what each moment tells
    /// assistive technology.
    Simulate {
        /// One component's name; every component otherwise.
        component: Option<String>,

        /// Fail where a control has nothing to call it or is too small to hit.
        #[arg(long)]
        check: bool,

        /// Where to write the JSON; nothing is written otherwise.
        #[arg(long, value_name = "FILE")]
        out: Option<PathBuf>,
    },
    /// Draw one component through the development solver and painter, and say what was found.
    Render {
        /// The component's name.
        component: String,

        /// The width to draw at, in points.
        #[arg(long, default_value_t = 390.0)]
        width: f64,

        /// The height to draw within, in points.
        #[arg(long, default_value_t = 844.0)]
        height: f64,

        /// The appearance: light, dark, light-contrast or dark-contrast.
        #[arg(long, default_value = "light")]
        theme: String,

        /// Where to write the image; `<component>.<theme>.<width>.png` beside the project otherwise.
        #[arg(long, value_name = "FILE")]
        out: Option<PathBuf>,
    },
    /// Resolve the toolchain profile and pin it, for an upgrade of anything.
    Upgrade {
        /// Rewrite weft.lock rather than only reporting.
        #[arg(long)]
        write: bool,
    },
    /// Speak the Language Server Protocol, so an editor shows the same diagnostics.
    Lsp,
    /// List the targets this build can write, and the languages it can read.
    Targets,
    /// Take a generated file out of Weft's hands, as ordinary code nobody regenerates.
    Eject {
        /// The generated file, or the component to eject by name with `--target`. Left out
        /// entirely with `--target` or `--all`, which take whole targets rather than one file.
        file: Option<PathBuf>,

        /// Eject every file this target holds, or one component's file in it with a name.
        #[arg(long)]
        target: Option<String>,

        /// Eject every file for every target: the whole project becomes the developer's.
        #[arg(long)]
        all: bool,
    },
    /// Turn a file, or a directory of them, that an application already has into Weft sources.
    Import {
        /// The file or directory to import.
        file: PathBuf,

        /// Write the source in this language rather than the one the file is written in.
        #[arg(long = "as")]
        as_language: Option<String>,

        /// Report what would be written without writing it.
        #[arg(long)]
        dry_run: bool,

        /// Write into this directory rather than the first the project lists.
        #[arg(long)]
        into: Option<PathBuf>,
    },
    /// Make another language the source for a component.
    Transfer {
        /// The component's name.
        component: String,

        /// The language to make the source.
        #[arg(long = "to")]
        to: String,
    },
    /// Write each target's generated output as that ecosystem's own package.
    Pack {
        /// Pack only this target.
        #[arg(long, value_name = "ID")]
        target: Option<String>,

        /// Write the packages under this directory rather than `packages`.
        #[arg(long, value_name = "DIR")]
        out: Option<PathBuf>,
    },
    /// Take the components of a packed project into this one.
    Add {
        /// The package directory, or the `weft` directory inside one.
        path: PathBuf,

        /// Report what would be taken without taking it.
        #[arg(long)]
        dry_run: bool,
    },
    /// Take a component this project added back out of it.
    Remove {
        /// The component's name.
        component: String,
    },
    /// Rewrite every Weft source file in the project's own formatting.
    Fmt {
        /// Report what would change without changing it.
        #[arg(long)]
        check: bool,
    },
}

/// What `weft project` can say about a project.
#[derive(Subcommand)]
enum ProjectCommand {
    /// Write the one build description: inputs, components, targets, outputs and ownership.
    Describe {
        /// Write it as JSON, which is what a build tool reads.
        #[arg(long)]
        json: bool,
    },
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let color: Color = cli.color.into();
    let root = cli
        .root
        .clone()
        .unwrap_or_else(|| std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")));

    run(cli.command, &root, color)
}

/// The commands that look at a component rather than build it: a render, its pin, its scene.
fn look(command: Command, root: &Path, color: Color) -> ExitCode {
    match command {
        Command::Compare {
            component,
            bless,
            out,
        } => compare::run(root, color, component.as_deref(), bless, out.as_deref()),
        Command::Contract {
            component,
            measured,
            out,
        } => contract::run(root, color, component.as_deref(), measured, out.as_deref()),
        Command::Report {
            out,
            expected,
            geometry,
            fixtures,
        } => match (expected, geometry, fixtures) {
            (Some(path), _, _) => report_card::expected(root, color, &path),
            (None, Some(path), _) => report_card::geometry(root, color, &path),
            (None, None, Some(path)) => report_card::fixtures(root, color, &path),
            (None, None, None) => report_card::run(root, color, out.as_deref()),
        },
        Command::Simulate {
            component,
            check,
            out,
        } => simulate::run(root, color, component.as_deref(), check, out.as_deref()),
        Command::Inspect {
            component,
            width,
            height,
            theme,
            out,
        } => inspect::run(
            root,
            color,
            &component,
            width,
            height,
            &theme,
            out.as_deref(),
        ),
        Command::Render {
            component,
            width,
            height,
            theme,
            out,
        } => render::run(
            root,
            color,
            &component,
            width,
            height,
            &theme,
            out.as_deref(),
        ),
        _ => unreachable!("only the looking commands come here"),
    }
}

/// Every other command, by name.
fn run(command: Command, root: &Path, color: Color) -> ExitCode {
    match command {
        Command::Explain { code, list } => {
            if list {
                list_codes();
                ExitCode::SUCCESS
            } else {
                explain(code.as_deref().unwrap_or_default(), color)
            }
        }
        Command::Init { force, language } => init::run(root, color, force, language.as_deref()),
        Command::Check => check::run(root, color),
        Command::Audit {
            directories,
            language,
            every,
        } => audit::run(root, &directories, language, every, color),
        Command::Dev { once } => dev::run(root, color, once),
        Command::Build {
            ir,
            dry_run,
            check,
            targets,
            out,
        } => build::run(
            root,
            color,
            &build::Options {
                write_ir: ir,
                dry_run,
                check,
                only: targets,
                out,
                changed: std::collections::BTreeSet::new(),
            },
        ),
        Command::Integrate { plan } => integrate::run(root, color, plan),
        Command::Project { command } => match command {
            ProjectCommand::Describe { json } => describe::run(root, color, json),
        },
        Command::Doctor => doctor::run(root, color),
        Command::Upgrade { write } => upgrade::run(root, color, write),
        Command::Lsp => lsp::run(root),
        Command::Targets => targets::run(root),
        Command::Eject { file, target, all } => manage::eject_all(
            root,
            file.as_deref().unwrap_or(std::path::Path::new("")),
            target.as_deref(),
            all,
            color,
        ),
        Command::Import {
            file,
            as_language,
            dry_run,
            into,
        } => import::run(
            root,
            &file,
            color,
            &import::Options {
                as_language,
                dry_run,
                into,
                quiet: false,
            },
        ),
        Command::Transfer { component, to } => manage::transfer(root, &component, &to, color),
        Command::Pack { target, out } => pack::run(root, color, out, target.as_deref()),
        Command::Add { path, dry_run } => pack::add(root, color, &path, dry_run),
        Command::Remove { component } => pack::remove(root, color, &component),
        Command::Fmt { check } => manage::fmt(root, color, check),
        Command::Compare { .. }
        | Command::Contract { .. }
        | Command::Simulate { .. }
        | Command::Inspect { .. }
        | Command::Render { .. }
        | Command::Report { .. } => look(command, root, color),
    }
}

fn list_codes() {
    for code in Code::ALL {
        println!("{code}  {}", code.title());
    }
}

fn explain(code: &str, color: Color) -> ExitCode {
    match code.parse::<Code>() {
        Ok(code) => {
            print!(
                "{}",
                diag::explain(code, color, report::stdout_is_terminal())
            );
            ExitCode::SUCCESS
        }
        Err(error) => {
            report::fail(
                &error.to_string(),
                "run `weft explain` with a code such as E0200",
            );
            ExitCode::FAILURE
        }
    }
}
