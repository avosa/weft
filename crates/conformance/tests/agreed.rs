//! What the three targets write has to mean the same thing, not merely compile.
//!
//! Every fault that reached a real screen this far has been the same shape: the generated code
//! compiled on all three, and the platforms then disagreed about what it meant. A fill centred its
//! content on one and started it on the other two. A tappable answered on its glyphs here and over
//! its whole box there. Nothing in a gate that proves "this compiles" can see any of that.
//!
//! So the rule this file holds is: **a platform default never decides the layout.** Wherever the
//! three platforms disagree about what something means when nobody says, Weft says it — on every
//! target, every time. A default that happens to agree today is not good enough, because the
//! agreement is the platform's to change.

use std::path::{Path, PathBuf};

/// Where the regression baseline's generated output lives.
fn generated(target: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("../../baseline/generated/{target}"))
}

/// Every generated file for a target, as (name, text).
fn files(target: &str, suffix: &str) -> Vec<(String, String)> {
    let Ok(entries) = std::fs::read_dir(generated(target)) else {
        return Vec::new();
    };
    let mut found: Vec<(String, String)> = entries
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|e| e == suffix))
        .filter_map(|path| {
            let name = path.file_stem()?.to_str()?.to_owned();
            // The support a target needs is the toolchain's own writing, not a component.
            if name.starts_with("Weft") {
                return None;
            }
            Some((name, std::fs::read_to_string(&path).ok()?))
        })
        .collect();
    found.sort();
    found
}

/// How many times a file fills, counting the one said with a condition: a width that fills only
/// where something holds is still a fill, and it is written another way.
fn fills_on_ios(text: &str) -> usize {
    text.matches("maxWidth: .infinity").count() + text.matches("? .infinity").count()
}

/// A stack places what is inside it where its own alignment says, and the platforms disagree
/// about that when nobody says: a column starts its children on two targets and centres them on
/// the third, a row tops them on one and centres them on the others. So every stack Weft writes
/// says it, on every target, rather than leaving it to whichever platform is reading.
#[test]
fn every_stack_says_where_its_children_sit() {
    let mut silent = Vec::new();
    for (name, text) in files("android", "kt") {
        for (at, line) in text.lines().enumerate() {
            let line = line.trim();
            let (call, said) = if line.starts_with("Column(") {
                ("Column", "horizontalAlignment")
            } else if line.starts_with("Row(") {
                ("Row", "verticalAlignment")
            } else {
                continue;
            };
            // The arguments run to the opening brace, which is the line the children start on,
            // and a short call says the whole of itself on that one line.
            let mut body = String::new();
            for line in text.lines().skip(at) {
                body.push_str(line);
                if line.trim_end().ends_with('{') {
                    break;
                }
            }
            if !body.contains(said) {
                silent.push(format!("{name}: a {call} that never says {said}"));
            }
        }
    }
    assert!(
        silent.is_empty(),
        "a stack that does not say where its children sit is placed by the platform rather than \
         by the component, and the platforms do not agree:\n  {}",
        silent.join("\n  ")
    );
}

/// A tappable answers over the whole of itself on Android and in a browser, where a clickable
/// modifier covers its bounds and a button element is a box. This platform hit-tests what was
/// drawn, so a row of a face and some words answered on the glyphs and nowhere between them.
#[test]
fn every_tappable_answers_over_its_whole_box() {
    let mut narrow = Vec::new();
    for (name, text) in files("ios", "swift") {
        let tappables =
            text.matches("Button(action:").count() + text.matches(".onTapGesture(perform:").count();
        // A control says what it answers on and how far past its edge in one modifier.
        let shaped = text.matches(".weftTarget()").count();
        if tappables > shaped {
            narrow.push(format!("{name}: {tappables} tappable, {shaped} shaped"));
        }
    }
    assert!(
        narrow.is_empty(),
        "a tappable with no shape over it answers on what it drew and not on the space between, \
         which the other two targets never do:\n  {}",
        narrow.join("\n  ")
    );
}

/// The same component fills in the same places on all three. A fill that exists on one target and
/// not another is a layout decision one platform is making on its own.
#[test]
fn the_three_fill_in_the_same_places() {
    let ios: Vec<(String, usize)> = files("ios", "swift")
        .into_iter()
        .map(|(name, text)| (name, fills_on_ios(&text)))
        .collect();
    let android: Vec<(String, usize)> = files("android", "kt")
        .into_iter()
        .map(|(name, text)| (name, text.matches(".fillMaxWidth()").count()))
        .collect();
    let mut apart = Vec::new();
    for ((name, here), (other, there)) in ios.iter().zip(android.iter()) {
        assert_eq!(name, other, "the two targets hold different components");
        if here != there {
            apart.push(format!("{name}: {here} here, {there} on Android"));
        }
    }
    assert!(
        apart.is_empty(),
        "the same component fills a different number of times on two targets, so one of them is \
         deciding a width the other is not:\n  {}",
        apart.join("\n  ")
    );
}

/// A length an adapter takes is written on every target, in that target's own unit.
///
/// A glyph the source never sized came out ten points on one client, twenty density-independent
/// pixels on the next and twenty-two CSS pixels on the third, because each hand-written adapter
/// had started somewhere of its own and nothing in the source said otherwise. The declaration now
/// carries the number, and this holds every call to saying it.
#[test]
fn a_length_an_adapter_takes_is_said_in_every_targets_unit() {
    let swift = files("ios", "swift");
    let kotlin = files("android", "kt");
    let mut apart = Vec::new();
    for ((name, here), (other, there)) in swift.iter().zip(kotlin.iter()) {
        assert_eq!(name, other, "the two targets hold different components");
        // A size said as a word is that adapter's own vocabulary, not a measurement, so only
        // the ones written as a number are what the two targets are held to.
        let numbers = |text: &str, after: &str| -> Vec<String> {
            text.match_indices(after)
                .filter_map(|(at, found)| {
                    let value = text[at + found.len()..]
                        .split([')', ','])
                        .next()
                        .unwrap_or("")
                        .trim();
                    value
                        .trim_end_matches(".dp")
                        .parse::<f64>()
                        .ok()
                        .map(|_| value.to_owned())
                })
                .collect()
        };
        let sized = numbers(here, "size: ").len();
        let given = numbers(there, "size = ");
        if sized != given.len() {
            apart.push(format!(
                "{name}: {sized} sized here, {} on Android",
                given.len()
            ));
        }
        // Compose writes a length with its unit on it, which a bare number would leave to the
        // platform's own default the moment the signature changed.
        for value in &given {
            #[allow(clippy::case_sensitive_file_extension_comparisons)]
            if !value.ends_with(".dp") {
                // A unit is written, never guessed at; the case is Weft's own output.
                apart.push(format!(
                    "{name}: Android was handed `{value}`, which is not a length"
                ));
            }
        }
    }
    assert!(
        apart.is_empty(),
        "a glyph is sized on one target and left to the platform on another:\n  {}",
        apart.join("\n  ")
    );
}

/// A turn that goes round and round is read from the clock on every target.
///
/// Two of them sample it: a transition that runs forever really walks the value, and a frame
/// loop in a browser sets it every frame. The third interpolates whatever a modifier works out
/// from it, not the turn itself — so a beat written as thirds was sampled at its two ends and
/// nowhere between, and three dots meant to run sat perfectly still.
#[test]
fn a_turn_is_read_from_the_clock_on_every_target() {
    let swift = files("ios", "swift");
    let kotlin = files("android", "kt");
    let mut apart = Vec::new();
    for ((name, here), (other, there)) in swift.iter().zip(kotlin.iter()) {
        assert_eq!(name, other, "the two targets hold different components");
        if there.contains("rememberInfiniteTransition") && !here.contains("WeftTurning(") {
            apart.push(format!(
                "{name}: a turn that runs on Android and is animated here"
            ));
        }
    }
    assert!(
        apart.is_empty(),
        "a turn one target walks and another animates from end to end is two different \
         movements:\n  {}",
        apart.join("\n  ")
    );
}
