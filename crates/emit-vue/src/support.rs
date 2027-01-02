//! The files a web project needs once: the token custom properties, the stylesheet, and the
//! composable that reads the width a parent gave.

use emit::{TokenNames, Writer, header, number};
use ir::{Target, Theme, TokenKind, WidthClass};
use plugin::{Generated, SupportContext};
use tokens::{Color, TokenSet};

use crate::style;

/// Every support file, in the order a reader would meet them.
pub fn files(context: &SupportContext<'_>, target: &Target) -> Vec<Generated> {
    let mut out = vec![
        Generated::new("weft-tokens.css", tokens(context, target)),
        Generated::new("weft.css", stylesheet(context, target)),
        Generated::new("weft-width.ts", width(context, target)),
    ];
    // A project that asks the application for nothing needs nothing to implement.
    if !context.capabilities.is_empty() {
        out.push(Generated::new(
            "weft-capabilities.ts",
            capabilities(context, target),
        ));
    }
    out
}

/// The design tokens, as custom properties, in both appearances and at every width class.
fn tokens(context: &SupportContext<'_>, target: &Target) -> String {
    let set = context.tokens;
    let mut w = Writer::new("  ");
    w.line(comment(context, target));
    w.blank();

    w.line(":root {");
    w.indented(|w| {
        declarations(w, set, WidthClass::Compact, Theme::Light);
        // What the device itself takes at an edge of the screen. A browser answers for its own
        // edges and reads nothing where there is nothing to take, which is a desktop window.
        w.line("--weft-safe-top: env(safe-area-inset-top, 0px);");
        w.line("--weft-safe-bottom: env(safe-area-inset-bottom, 0px);");
    });
    w.line("}");
    w.blank();

    // The dark appearance follows the system, and a page that pins one wins over it.
    w.line("@media (prefers-color-scheme: dark) {");
    w.indented(|w| {
        w.line(":root:not([data-weft-theme='light']) {");
        w.indented(|w| colors_only(w, set, WidthClass::Compact, Theme::Dark));
        w.line("}");
    });
    w.line("}");
    w.blank();
    w.line("[data-weft-theme='dark'] {");
    w.indented(|w| colors_only(w, set, WidthClass::Compact, Theme::Dark));
    w.line("}");
    w.blank();
    w.line("[data-weft-theme='light'] {");
    w.indented(|w| colors_only(w, set, WidthClass::Compact, Theme::Light));
    w.line("}");
    w.blank();
    // A reader who asked for more contrast: only the colours given a higher-contrast form
    // move, under the same three doors the appearance itself comes through.
    let light_more = has_forms(set, Theme::LightContrast);
    let dark_more = has_forms(set, Theme::DarkContrast);
    if light_more || dark_more {
        w.line("@media (prefers-contrast: more) {");
        w.indented(|w| {
            if light_more {
                w.line(":root, [data-weft-theme='light'] {");
                w.indented(|w| contrast_only(w, set, WidthClass::Compact, Theme::LightContrast));
                w.line("}");
            }
            if dark_more {
                w.line("[data-weft-theme='dark'] {");
                w.indented(|w| contrast_only(w, set, WidthClass::Compact, Theme::DarkContrast));
                w.line("}");
            }
        });
        w.line("}");
        if dark_more {
            w.line("@media (prefers-contrast: more) and (prefers-color-scheme: dark) {");
            w.indented(|w| {
                w.line(":root:not([data-weft-theme='light']) {");
                w.indented(|w| contrast_only(w, set, WidthClass::Compact, Theme::DarkContrast));
                w.line("}");
            });
            w.line("}");
        }
        w.blank();
    }

    // A token that varies by width class changes behind the same property, so a component reads
    // the property and never the class.
    for class in WidthClass::ALL {
        if class == WidthClass::Compact {
            continue;
        }
        let varying: Vec<_> = set
            .iter()
            .filter(|(token, _)| emit::varies_by_width(set, token))
            .map(|(token, _)| token.clone())
            .collect();
        if varying.is_empty() {
            continue;
        }
        // The window, not a container: these are set on the root, and nothing that can be a
        // query container is ever an ancestor of the root, so written as a container query every
        // one of them was inert — a browser drew the phone's values on a laptop while every
        // other target drew the laptop's. The stylesheet reads the window for the same reason.
        w.line(format!("@media (min-width: {}px) {{", class.min_width()));
        w.indented(|w| {
            w.line(":root, :host {");
            w.indented(|w| {
                for token in &varying {
                    if let Some(value) = literal(set, token, class, Theme::Light) {
                        w.line(format!("{}: {value};", TokenNames::custom_property(token)));
                    }
                }
            });
            w.line("}");
        });
        w.line("}");
    }

    w.finish()
}

/// Every token as a custom property.
fn declarations(w: &mut Writer, set: &TokenSet, class: WidthClass, theme: Theme) {
    for kind in TokenKind::ALL {
        let names: Vec<_> = set.in_group(kind).cloned().collect();
        if names.is_empty() {
            continue;
        }
        w.line(format!("/* {} */", kind.prefix()));
        for token in names {
            if let Some(value) = literal(set, &token, class, theme) {
                w.line(format!("{}: {value};", TokenNames::custom_property(&token)));
            }
        }
    }
}

/// Only the colours, which is all an appearance changes.
fn colors_only(w: &mut Writer, set: &TokenSet, class: WidthClass, theme: Theme) {
    for token in set.in_group(TokenKind::Color) {
        if let Some(value) = literal(set, token, class, theme) {
            w.line(format!("{}: {value};", TokenNames::custom_property(token)));
        }
    }
}

/// Whether any colour was given a form for `theme` itself.
fn has_forms(set: &TokenSet, theme: Theme) -> bool {
    set.in_group(TokenKind::Color)
        .any(|token| set.given(token, WidthClass::Compact, theme).is_some())
}

/// The colours given a form for `theme` itself, which is a higher-contrast one.
fn contrast_only(w: &mut Writer, set: &TokenSet, class: WidthClass, theme: Theme) {
    for token in set.in_group(TokenKind::Color) {
        if let Some(tokens::TokenValue::Color { color }) = set.given(token, class, theme) {
            w.line(format!(
                "{}: {};",
                TokenNames::custom_property(token),
                css_color(*color)
            ));
        }
    }
}

/// One token's value as CSS.
fn literal(
    set: &TokenSet,
    token: &ir::TokenRef,
    class: WidthClass,
    theme: Theme,
) -> Option<String> {
    Some(match set.get(token, class, theme)? {
        tokens::TokenValue::Color { color } => css_color(*color),
        tokens::TokenValue::Dimension { value } => format!("{}px", number(*value)),
        tokens::TokenValue::Number { value } => number(*value),
        tokens::TokenValue::Gradient { gradient } => {
            // An angle, because that is how CSS says which way a fill runs: 180 degrees is down,
            // 90 is across, and 135 is the diagonal from the top leading corner.
            let angle = match gradient.direction {
                tokens::Direction::Down => "180deg",
                tokens::Direction::Across => "90deg",
                tokens::Direction::Diagonal => "135deg",
            };
            let stops: Vec<String> = gradient
                .stops
                .iter()
                .map(|stop| {
                    format!(
                        "{} {}%",
                        css_color(stop.color),
                        number(stop.position * 100.0)
                    )
                })
                .collect();
            format!("linear-gradient({angle}, {})", stops.join(", "))
        }
        tokens::TokenValue::Duration { milliseconds } => {
            format!("{}ms", number(*milliseconds))
        }
        // The curve a change follows, as CSS names one.
        tokens::TokenValue::Curve { points } => format!(
            "cubic-bezier({}, {}, {}, {})",
            number(points[0]),
            number(points[1]),
            number(points[2]),
            number(points[3])
        ),
        tokens::TokenValue::Typography { typography } => {
            // The shorthand, so one property carries a whole style.
            let family = if typography.families.is_empty() {
                "system-ui, sans-serif".to_owned()
            } else {
                typography
                    .families
                    .iter()
                    .map(|family| {
                        if family.contains(' ') {
                            format!("'{family}'")
                        } else {
                            family.clone()
                        }
                    })
                    .collect::<Vec<_>>()
                    .join(", ")
            };
            // Sizes in rem, so the reader's own browser text size scales every word: sixteen
            // pixels is the root a browser starts from, and a size is its share of that.
            let line_height = typography
                .line_height
                .map_or_else(|| "normal".to_owned(), |value| format!("{}rem", rem(value)));
            format!(
                "{} {}rem/{} {}",
                typography.weight.0,
                rem(typography.size),
                line_height,
                family
            )
        }
    })
}

/// A length in rem to the ten-thousandth, which keeps a pixel size exact at the browser's root
/// of sixteen: seventeen pixels is 1.0625rem, and three decimals would have lost a hundredth.
fn rem(pixels: f64) -> String {
    let text = format!("{:.4}", pixels / 16.0);
    text.trim_end_matches('0').trim_end_matches('.').to_owned()
}

/// A colour as CSS, in the shortest exact form.
fn css_color(color: Color) -> String {
    if color.is_opaque() {
        color.hex()
    } else {
        let [red, green, blue, alpha] = color.components();
        let _ = (red, green, blue);
        format!(
            "rgb({} {} {} / {})",
            color.red,
            color.green,
            color.blue,
            number(alpha * 100.0) + "%"
        )
    }
}

/// The stylesheet, with its header.
fn stylesheet(context: &SupportContext<'_>, target: &Target) -> String {
    format!("{}\n\n{}", comment(context, target), style::sheet())
}

/// The composable that reads the width a parent gave.
fn width(context: &SupportContext<'_>, target: &Target) -> String {
    let mut w = Writer::new("  ");
    for line in header(
        "//",
        std::path::Path::new("weft.config"),
        context.weft_version,
        target,
    )
    .lines()
    {
        w.line(line);
    }
    w.blank();
    w.line("import { onMounted, onUnmounted, ref, watch, type Ref } from 'vue'");
    w.blank();
    classes(&mut w);
    picker(&mut w);
    taps(&mut w);
    reader(&mut w);
    w.blank();
    window_width_reader(&mut w);
    w.blank();
    still_preferred(&mut w);
    w.blank();
    turning(&mut w);
    w.finish()
}

/// A value that goes from nothing to one over a length of time and begins again, for as long as
/// the page holds it. A loading sweep and a pulsing dot are the same thing: one number going
/// round, with the arrangement reading it.
/// The curves the loop shapes a turn with, the ones `SwiftUI` and Compose draw.
fn curves(w: &mut Writer) {
    w.line(
        "/** The ease-in-out curve every platform draws, cubic-bezier(0.42, 0, 0.58, 1), solved \
         for a progress. */",
    );
    w.block("function weftEaseInOut(progress: number): number {", "}", |w| {
        w.line("if (progress <= 0) return 0");
        w.line("if (progress >= 1) return 1");
        w.line("const bezier = (a: number, b: number, t: number) => 3 * a * (1 - t) * (1 - t) * t + 3 * b * (1 - t) * t * t + t * t * t");
        w.line("let t = progress");
        w.block("for (let i = 0; i < 8; i++) {", "}", |w| {
            w.line("const x = bezier(0.42, 0.58, t) - progress");
            w.line("const slope = 3 * 0.42 * (1 - t) * (1 - t) + 6 * (0.58 - 0.42) * (1 - t) * t + 3 * (1 - 0.58) * t * t");
            w.line("if (Math.abs(x) < 1e-5 || slope === 0) break");
            w.line("t -= x / slope");
        });
        w.line("return bezier(0, 1, t)");
    });
    w.blank();
    w.line(
        "/** A spring settling at one, the one SwiftUI draws for a turn that goes once: a damping \
         fraction of 0.58 over a response of the turn's length, where `at` is time in lengths. */",
    );
    w.block("function weftSettle(at: number): number {", "}", |w| {
        w.line("if (at <= 0) return 0");
        w.line("const damping = 0.58");
        w.line("const omega = 2 * Math.PI");
        w.line("const damped = omega * Math.sqrt(1 - damping * damping)");
        w.line("const decay = Math.exp(-damping * omega * at)");
        w.line("return 1 - decay * (Math.cos(damped * at) + (damping * omega / damped) * Math.sin(damped * at))");
    });
    w.blank();
}

fn turning(w: &mut Writer) {
    w.line(
        "/** How long a length of time is in milliseconds, given the way a token writes one: a \
         custom property to look up, or a time with its unit. */",
    );
    curves(w);
    w.block(
        "function weftMilliseconds(written: string): number {",
        "}",
        |w| {
            w.line("const named = written.trim().match(/^var\\((--[^),]+)/)");
            w.block("const value = named", "", |w| {
                w.line(
                "? getComputedStyle(document.documentElement).getPropertyValue(named[1]).trim()",
            );
                w.line(": written.trim()");
            });
            w.line("const number = Number.parseFloat(value)");
            w.line("if (Number.isNaN(number)) return 0");
            w.line("return value.endsWith('ms') ? number : number * 1000");
        },
    );
    w.blank();
    w.line(
        "/** A number going from 0 to 1 over the given time, again and again, or out and back \
         again where it is told to come back the way it went. It stays at 0 for somebody who \
         asked for less movement. */",
    );
    w.block(
        "export function useWeftLoop(duration: string | number, turning: 'over' | 'back' | \
         'once' = 'over', after: string | number = 0, share = 0, when?: () => boolean): \
         Ref<number> {",
        "}",
        |w| {
            w.line("const turn = ref(0)");
            w.line("let frame = 0");
            w.line("let started = 0");
            w.line("let length = 0");
            w.line("let waited = 0");
            w.blank();
            w.block("const step = (now: number) => {", "}", |w| {
                w.line("if (started === 0) started = now + waited");
                w.block("if (now < started) {", "}", |w| {
                    w.line("frame = requestAnimationFrame(step)");
                    w.line("return");
                });
                // A value that goes once stops at the end rather than starting again; one that
                // comes back the way it went reads the far half of the cycle as the near half in
                // reverse.
                // The curves are the ones SwiftUI and Compose draw: a turn that goes once settles
                // like a spring, one that comes back eases in and out, one that goes round is even.
                w.block("if (turning === 'once') {", "}", |w| {
                    w.line("const at = (now - started) / length");
                    w.line("turn.value = weftSettle(at)");
                    w.block("if (at >= 3) {", "}", |w| {
                        w.line("turn.value = 1");
                        w.line("frame = 0");
                        w.line("return");
                    });
                });
                w.block("else {", "}", |w| {
                    w.line("const through = ((now - started) % length) / length");
                    w.line(
                        "turn.value = turning === 'back' ? weftEaseInOut(1 - Math.abs(through * 2 - 1)) : through",
                    );
                });
                w.line("frame = requestAnimationFrame(step)");
            });
            w.blank();
            w.block("onMounted(() => {", "})", |w| {
                w.line("if (window.matchMedia('(prefers-reduced-motion: reduce)').matches) return");
                w.line(
                    "length = Math.max(typeof duration === 'number' ? duration * 1000 : \
                     weftMilliseconds(duration), 1)",
                );
                // A beat that waits on something runs each time that becomes true, and at no
                // other moment: not while it stays true, not when it goes false, and not on
                // mounting with it already true.
                w.block("if (when !== undefined) {", "}", |w| {
                    w.block("watch(when, (now, was) => {", "})", |w| {
                        w.line("if (!now || was) return");
                        w.line("started = 0");
                        w.line("turn.value = 0");
                        w.line("if (frame === 0) frame = requestAnimationFrame(step)");
                    });
                    w.line("return");
                });
                // Five bars breathing in lockstep read as one bar; started a moment apart they
                // read as sound.
                w.line(
                    "waited = typeof after === 'number' ? after * 1000 : \
                     weftMilliseconds(after)",
                );
                // A share of the turn rather than a length: only the page knows how many
                // milliseconds a custom property resolves to, so the share is taken here.
                w.line("if (share !== 0) waited = length * share");
                w.line("frame = requestAnimationFrame(step)");
            });
            w.blank();
            w.block("onUnmounted(() => {", "})", |w| {
                w.line("if (frame !== 0) cancelAnimationFrame(frame)");
            });
            w.blank();
            w.line("return turn");
        },
    );
}

/// Whether the person using the browser asked for less movement. Weft carries motion, so it
/// carries the setting that governs it, and this is the platform answering.
fn still_preferred(w: &mut Writer) {
    w.line(
        "/** Whether the person reading this page asked for less movement, which every \
         animation Weft writes reads before it runs. */",
    );
    w.block(
        "export function useWeftStillPreferred(): Ref<boolean> {",
        "}",
        |w| {
            w.line("const asked = window.matchMedia('(prefers-reduced-motion: reduce)')");
            w.line("const current = ref(asked.matches)");
            w.line("const read = () => { current.value = asked.matches }");
            w.blank();
            w.block("onMounted(() => {", "})", |w| {
                w.line("read()");
                w.line("asked.addEventListener('change', read)");
            });
            w.blank();
            w.block("onUnmounted(() => {", "})", |w| {
                w.line("asked.removeEventListener('change', read)");
            });
            w.blank();
            w.line("return current");
        },
    );
}

/// The five classes and the width each begins at.
fn classes(w: &mut Writer) {
    w.line("/** The five width classes, smallest first. */");
    let names: Vec<String> = WidthClass::ALL
        .into_iter()
        .map(|class| format!("'{}'", class.as_str()))
        .collect();
    w.line(format!(
        "export const weftWidthClasses = [{}] as const",
        names.join(", ")
    ));
    w.blank();
    w.line("export type WeftWidthClass = (typeof weftWidthClasses)[number]");
    w.blank();
    w.line(
        "/** A whole number: a count of places, of tiles, of seconds. TypeScript has one number",
    );
    w.line(" *  and the native platforms have two, so a component written here says which it");
    w.line(" *  means, and a phone gets an `Int` rather than a `Double`. */");
    w.line("export type Whole = number");
    w.blank();
    w.line("/** A design token, by the kind it is. Every native platform has a type for each of");
    w.line(" *  these and TypeScript has none — a colour and a word are both a string — so a");
    w.line(" *  component written here says which it means, and the colour a prop takes keeps its");
    w.line(" *  token default on a phone instead of reading back as a word. */");
    for name in [
        "Colour",
        "Length",
        "TypeStyle",
        "Corner",
        "Duration",
        "Gradient",
    ] {
        w.line(format!("export type {name} = string"));
    }
    w.blank();
    w.line("/** The smallest width, in CSS pixels, that falls in each class. */");
    w.line("export const weftWidthBreakpoints: Record<WeftWidthClass, number> = {");
    w.indented(|w| {
        for class in WidthClass::ALL {
            w.line(format!("{}: {},", class.as_str(), class.min_width()));
        }
    });
    w.line("}");
    w.blank();
    w.line("/** The class a width falls in. */");
    w.block(
        "export function weftClassOf(width: number): WeftWidthClass {",
        "}",
        |w| {
            w.line("let found: WeftWidthClass = 'compact'");
            w.block("for (const candidate of weftWidthClasses) {", "}", |w| {
                w.block(
                    "if (width >= weftWidthBreakpoints[candidate]) {",
                    "}",
                    |w| {
                        w.line("found = candidate");
                    },
                );
            });
            w.line("return found");
        },
    );
    w.blank();
}

/// One click handler that tells one tap from two: the single waits out the beat a second tap
/// would land in, and a second tap inside it is the double. Kept per element, so two controls
/// tapped in turn are two singles.
fn taps(w: &mut Writer) {
    w.line("const weftTapBeat = 260");
    w.line("const weftTapWaiting = new WeakMap<EventTarget, ReturnType<typeof setTimeout>>()");
    w.line(
        "/** Call `once` after a beat with no second tap, or `twice` on a second tap within it. */",
    );
    w.block(
        "export function weftTaps(event: Event, once: () => void, twice: () => void): void {",
        "}",
        |w| {
            w.line("const target = event.currentTarget");
            w.line("if (!target) { once(); return }");
            w.line("const waiting = weftTapWaiting.get(target)");
            w.block("if (waiting !== undefined) {", "}", |w| {
                w.line("clearTimeout(waiting)");
                w.line("weftTapWaiting.delete(target)");
                w.line("twice()");
                w.line("return");
            });
            w.line("weftTapWaiting.set(target, setTimeout(() => { weftTapWaiting.delete(target); once() }, weftTapBeat))");
        },
    );
    w.blank();
}

/// The value picker every responsive value goes through.
fn picker(w: &mut Writer) {
    w.line(
        "/** The value written for a class, or the nearest smaller one that has a value. A value \
         written only for a wide class still draws on a phone rather than vanishing. */",
    );
    w.line("export function weftPick<T>(");
    w.indented(|w| {
        w.line("values: Partial<Record<WeftWidthClass, T>>,");
        w.line("width: WeftWidthClass,");
    });
    w.line("): T | undefined {");
    w.indented(|w| {
        w.line("const index = weftWidthClasses.indexOf(width)");
        w.block("for (let i = index; i >= 0; i -= 1) {", "}", |w| {
            w.line("const value = values[weftWidthClasses[i]]");
            w.line("if (value !== undefined) return value");
        });
        w.block("for (const candidate of weftWidthClasses) {", "}", |w| {
            w.line("const value = values[candidate]");
            w.line("if (value !== undefined) return value");
        });
        w.line("return undefined");
    });
    w.line("}");
    w.blank();
}

/// The composable that measures the space a parent gave.
fn reader(w: &mut Writer) {
    w.line(
        "/** Reads the width a component's own element has, not the window's, so a component \
         adapts to the space its parent gives it. */",
    );
    w.block(
        "export function useWeftWidth(): Ref<WeftWidthClass> {",
        "}",
        |w| {
            w.line("const current = ref<WeftWidthClass>('compact')");
            w.line("let observer: ResizeObserver | undefined");
            w.blank();
            w.block("onMounted(() => {", "})", |w| {
                w.line("const element = document.currentScript?.parentElement ?? document.body");
                w.block("observer = new ResizeObserver((entries) => {", "})", |w| {
                    w.line("const width = entries[0]?.contentRect.width ?? 0");
                    w.line("current.value = weftClassOf(width)");
                });
                w.line("observer.observe(element)");
                w.line("current.value = weftClassOf(element.clientWidth)");
            });
            w.blank();
            w.block("onUnmounted(() => {", "})", |w| {
                w.line("observer?.disconnect()");
                w.line("observer = undefined");
            });
            w.blank();
            w.line("return current");
        },
    );
}

/// The reader for the window's width, which a component asks for by name.
fn window_width_reader(w: &mut Writer) {
    w.line(
        "/** Reads the width of the window, for a component that adapts to the device rather \
         than to the space its parent gives it. */",
    );
    w.block(
        "export function useWeftWindowWidth(): Ref<WeftWidthClass> {",
        "}",
        |w| {
            w.line("const current = ref<WeftWidthClass>('compact')");
            w.line("const read = () => { current.value = weftClassOf(window.innerWidth) }");
            w.blank();
            w.block("onMounted(() => {", "})", |w| {
                w.line("read()");
                w.line("window.addEventListener('resize', read, { passive: true })");
            });
            w.blank();
            w.block("onUnmounted(() => {", "})", |w| {
                w.line("window.removeEventListener('resize', read)");
            });
            w.blank();
            w.line("return current");
        },
    );
}

/// The header a stylesheet carries, in CSS comment form.
fn comment(context: &SupportContext<'_>, target: &Target) -> String {
    let mut out = String::from("/*\n");
    for line in header(
        "",
        std::path::Path::new("weft.config"),
        context.weft_version,
        target,
    )
    .lines()
    {
        out.push_str("  ");
        out.push_str(line.trim());
        out.push('\n');
    }
    out.push_str("*/");
    out
}

/// The type the application satisfies for everything its components ask it to do.
///
/// A capability is a call, not a view. The signature is written here and the implementation is the
/// application's, so TypeScript checks the call site like any other — no bridge, no string-keyed
/// lookup, and no JSON for a call that never leaves the browser.
pub fn capabilities(context: &SupportContext<'_>, target: &Target) -> String {
    let mut w = Writer::new("  ");
    for line in header(
        "//",
        std::path::Path::new("weft.config"),
        context.weft_version,
        target,
    )
    .lines()
    {
        w.line(line);
    }
    w.blank();

    // A capability answers with the application's own types, so the file imports what it names.
    if let Some(module) = context
        .config
        .models
        .module(&Target::known(Target::WEB))
        .map(str::trim)
        .filter(|module| !module.is_empty())
    {
        let mut models: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();
        for name in context.capabilities.names() {
            let Some(capability) = context.capabilities.get(name) else {
                continue;
            };
            for ty in capability.types() {
                if let Some(model) = model_name(&ty) {
                    models.insert(model);
                }
            }
        }
        if !models.is_empty() {
            w.line(format!(
                "import type {{ {} }} from '{module}'",
                models.into_iter().collect::<Vec<_>>().join(", ")
            ));
            w.blank();
        }
    }

    // Each failure is a name the application answers with, so a caller handles what can actually
    // happen rather than catching anything at all.
    for name in context.capabilities.names() {
        let Some(capability) = context.capabilities.get(name) else {
            continue;
        };
        if capability.fails.is_empty() {
            continue;
        }
        w.comment(
            "// ",
            &format!("What {name} can answer with when it cannot."),
        );
        let cases: Vec<String> = capability
            .fails
            .iter()
            .map(|case| format!("'{case}'"))
            .collect();
        w.line(format!("export type {name}Problem = {}", cases.join(" | ")));
        w.blank();
    }

    w.comment(
        "// ",
        "Everything this project's components ask the application to do. One type, satisfied once, \
         handed to whatever needs it.",
    );
    w.block("export interface WeftCapabilities {", "}", |w| {
        for (at, name) in context.capabilities.names().enumerate() {
            let Some(capability) = context.capabilities.get(name) else {
                continue;
            };
            if at > 0 {
                w.blank();
            }
            w.comment("// ", &capability.doc);
            w.line(signature(name, capability));
        }
    });
    w.finish()
}

/// One capability as the TypeScript an interface declares.
fn signature(name: &str, capability: &pass::Capability) -> String {
    let parameters: Vec<String> = capability
        .takes
        .iter()
        .map(|parameter| {
            format!(
                "{}: {}",
                parameter.name,
                ts_of(&parameter.takes).unwrap_or_else(|| "string".to_owned())
            )
        })
        .collect();
    let gives = capability
        .gives
        .as_deref()
        .and_then(ts_of)
        .unwrap_or_else(|| "void".to_owned());
    // Anything that can be given up on takes the signal to give up on it: the browser's own
    // `AbortSignal`, which is where every web API puts cancellation.
    let mut parameters = parameters;
    if capability.cancellable {
        parameters.push("signal?: AbortSignal".to_owned());
    }
    // A call that can fail says so by what it answers with, because a thrown value in TypeScript
    // has no type at all: a caller that must handle a failure has to be able to see it. A call
    // that can neither fail nor be given up on answers at once, the same as it does on a phone:
    // a promise there would be a promise with nothing to wait for.
    let answer = match (capability.cancellable, capability.fails.is_empty()) {
        (false, true) => gives,
        (_, true) => format!("Promise<{gives}>"),
        _ => format!("Promise<{gives} | {name}Problem>"),
    };
    format!(
        "{}({}): {answer}",
        emit::lower_camel(name),
        parameters.join(", ")
    )
}

/// A declared type as `TypeScript`, or nothing where there is nothing to write.
fn ts_of(written: &str) -> Option<String> {
    pass::read_type(written).map(|ty| crate::ts_type(&ty))
}

/// The model a type names, however deep it is wrapped.
fn model_name(ty: &ir::Type) -> Option<String> {
    match ty {
        ir::Type::Model { name, .. } => Some(name.clone()),
        ir::Type::List { of } | ir::Type::Optional { of } => model_name(of),
        _ => None,
    }
}
