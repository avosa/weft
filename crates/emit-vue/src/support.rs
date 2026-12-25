//! The files a web project needs once: the token custom properties, the stylesheet, and the
//! composable that reads the width a parent gave.

use emit::{TokenNames, Writer, header, number};
use ir::{Target, Theme, TokenKind, WidthClass};
use plugin::{Generated, SupportContext};
use tokens::{Color, TokenSet};

use crate::style;

/// Every support file, in the order a reader would meet them.
pub fn files(context: &SupportContext<'_>, target: &Target) -> Vec<Generated> {
    vec![
        Generated::new("weft-tokens.css", tokens(context, target)),
        Generated::new("weft.css", stylesheet(context, target)),
        Generated::new("weft-width.ts", width(context, target)),
    ]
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
        w.line(format!(
            "@container (min-width: {}px) {{",
            class.min_width()
        ));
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
            let line_height = typography.line_height.map_or_else(
                || "normal".to_owned(),
                |value| format!("{}px", number(value)),
            );
            format!(
                "{} {}px/{} {}",
                typography.weight.0,
                number(typography.size),
                line_height,
                family
            )
        }
    })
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
    w.line("import { onMounted, onUnmounted, ref, type Ref } from 'vue'");
    w.blank();
    classes(&mut w);
    picker(&mut w);
    reader(&mut w);
    w.blank();
    window_width_reader(&mut w);
    w.finish()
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
