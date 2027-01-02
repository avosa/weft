//! `weft compare`: every component drawn by the development painter against the render pinned
//! for it, so a change in a reader, a pass or an emitter that moves a pixel is a difference a
//! person blesses on purpose. What is pinned is a digest of the pixels, not the picture: the
//! picture is written beside the pin only when it differs, for somebody to look at.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use diag::{Color, Report};

use crate::report;

/// The cells a project is pinned against: its own where it names them, and the four a preview
/// covers where it names none. A layout that only holds at one width fails here rather than on
/// somebody's tablet.
pub fn viewports(open: &session::Session) -> Vec<config::Viewport> {
    if open.weft.config.viewports.is_empty() {
        config::Viewport::preview()
    } else {
        open.weft.config.viewports.clone()
    }
}

/// Compare `component`, or every component, against the pins under `out`; with `bless`, write
/// the pins instead.
pub fn run(
    root: &Path,
    color: Color,
    component: Option<&str>,
    bless: bool,
    out: Option<&Path>,
) -> ExitCode {
    let mut diagnostics = Report::new();
    let Some(mut open) = session::Session::open(root, &mut diagnostics) else {
        eprintln!("{}", diagnostics.render(color, false));
        return ExitCode::FAILURE;
    };
    open.refresh(&mut diagnostics);
    let pins: PathBuf = out.map_or_else(|| root.join("renders"), Path::to_path_buf);
    if bless && let Err(error) = std::fs::create_dir_all(&pins) {
        report::fail(
            &format!("{} could not be made: {error}", pins.display()),
            "pass --out with a directory that can be written",
        );
        return ExitCode::FAILURE;
    }
    let chosen: Vec<&ir::Component> = open
        .components
        .iter()
        .filter(|c| component.is_none_or(|name| c.name == name))
        .collect();
    if chosen.is_empty() {
        report::fail(
            &format!("no component is called `{}`", component.unwrap_or_default()),
            "pass a name the project holds, or none for every component",
        );
        return ExitCode::FAILURE;
    }
    let (mut same, mut blessed, mut moved, mut unpinned) = (0usize, 0usize, Vec::new(), Vec::new());
    let cells = viewports(&open);
    for component in chosen {
        for cell in &cells {
            for theme in ir::Theme::BOTH {
                let (_, _, image) =
                    crate::render::draw(&open, component, cell.width, cell.height, theme);
                let name = format!("{}.{theme}.{}", component.name, cell.name);
                let pin = pins.join(format!("{name}.pin"));
                let now = format!(
                    "{}x{} {:016x}\n",
                    image.width,
                    image.height,
                    digest(&image.pixels)
                );
                if bless {
                    if std::fs::write(&pin, &now).is_err() {
                        report::fail(&format!("{} could not be written", pin.display()), "");
                        return ExitCode::FAILURE;
                    }
                    blessed += 1;
                    continue;
                }
                match std::fs::read_to_string(&pin) {
                    Ok(was) if was == now => same += 1,
                    Ok(_) => {
                        let picture = pins.join(format!("{name}.png"));
                        let _ = std::fs::write(&picture, render::to_png(&image));
                        moved.push(format!("{name} (drawn to {})", picture.display()));
                    }
                    Err(_) => unpinned.push(name),
                }
            }
        }
    }
    if bless {
        report::done(&format!(
            "pinned {blessed} renders under {}",
            pins.display()
        ));
        return ExitCode::SUCCESS;
    }
    if moved.is_empty() && unpinned.is_empty() {
        report::done(&format!("{same} renders match their pins"));
        return ExitCode::SUCCESS;
    }
    for name in &moved {
        report::fail(&format!("{name} is not what was pinned"), "");
    }
    for name in &unpinned {
        report::fail(&format!("{name} has no pin"), "");
    }
    report::fail(
        &format!(
            "{} renders moved and {} have no pin",
            moved.len(),
            unpinned.len()
        ),
        "look at what was drawn, then `weft compare --bless` to pin what is right",
    );
    ExitCode::FAILURE
}

/// A digest of the pixels, FNV-1a over 64 bits: enough to tell a changed picture from the same
/// one, which is all a pin is for, and nothing to download.
fn digest(bytes: &[u8]) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in bytes {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}
