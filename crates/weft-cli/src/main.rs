//! The `weft` command line.

mod build;
mod check;
mod doctor;
mod registry;
mod report;
mod targets;

use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Parser, Subcommand, ValueEnum};
use weft_diag::{Code, Color};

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
    /// Read every component and run every rule, writing nothing.
    Check,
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
    },
    /// Check the project's toolchain versions against what this Weft release generates for.
    Doctor,
    /// List the targets this build can write, and the languages it can read.
    Targets,
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let color: Color = cli.color.into();
    let root = cli
        .root
        .clone()
        .unwrap_or_else(|| std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")));

    match cli.command {
        Command::Explain { code, list } => {
            if list {
                list_codes();
                ExitCode::SUCCESS
            } else {
                explain(code.as_deref().unwrap_or_default(), color)
            }
        }
        Command::Check => check::run(&root, color),
        Command::Build { ir, dry_run, check } => build::run(&root, color, ir, dry_run, check),
        Command::Doctor => doctor::run(&root, color),
        Command::Targets => targets::run(),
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
                weft_diag::explain(code, color, report::stdout_is_terminal())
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
