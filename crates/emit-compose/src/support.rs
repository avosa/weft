//! The files a project needs once: the tokens, the width reader, the theme and the image.

use config::Config;
use emit::{TokenNames, Writer, header, number};
use ir::{Target, Theme, TokenKind, WidthClass};
use plugin::{Generated, SupportContext};
use tokens::{Color, TokenSet};

/// The package the generated Kotlin declares, taken from the output directory.
///
/// A Gradle module's package has to match its path, so the path is the one source of truth and
/// the package follows it rather than being configured twice.
pub fn package(config: &Config) -> String {
    let directory = config.output_dir(&Target::known(Target::ANDROID));
    let parts: Vec<String> = directory
        .components()
        .map(|part| part.as_os_str().to_string_lossy().to_string())
        .skip_while(|part| part != "kotlin" && part != "java")
        .skip(1)
        .filter(|part| !part.is_empty())
        .collect();
    if parts.is_empty() {
        "weft.generated".to_owned()
    } else {
        parts.join(".")
    }
}

/// Every support file, in the order a reader would meet them.
pub fn files(context: &SupportContext<'_>, target: &Target) -> Vec<Generated> {
    let mut out = vec![
        Generated::new("WeftTokens.kt", tokens(context, target)),
        Generated::new("WeftWidth.kt", width(context, target)),
        Generated::new("WeftSupport.kt", views(context, target)),
    ];
    // A project that asks the application for nothing needs nothing to implement.
    if !context.capabilities.is_empty() {
        out.push(Generated::new(
            "WeftCapabilities.kt",
            capabilities(context, target),
        ));
    }
    out
}

/// The design tokens, as objects whose members are the names a designer wrote.
fn tokens(context: &SupportContext<'_>, target: &Target) -> String {
    let set = context.tokens;
    let mut w = Writer::spaces();
    w.line(head(context, target));
    w.blank();
    w.line(format!("package {}", package(context.config)));
    w.blank();
    // A fill that runs between colours needs the brush and the two corners it runs between.
    let has_gradient = set.in_group(TokenKind::Gradient).next().is_some();
    // A curve a design names is an easing, made of the same four numbers on every target.
    let has_curve = set.in_group(TokenKind::Curve).next().is_some();
    for import in [
        "androidx.compose.animation.core.CubicBezierEasing",
        "androidx.compose.animation.core.Easing",
        "androidx.compose.runtime.Composable",
        "androidx.compose.ui.geometry.Offset",
        "androidx.compose.ui.graphics.Brush",
        "androidx.compose.ui.graphics.Color",
        "androidx.compose.ui.text.TextStyle",
        "androidx.compose.ui.text.font.FontWeight",
        "androidx.compose.ui.unit.Dp",
        "androidx.compose.ui.unit.dp",
        "androidx.compose.ui.unit.sp",
    ] {
        // Nothing unused: a project with no gradient never sees the brush.
        if !has_gradient && (import.contains("Brush") || import.contains("Offset")) {
            continue;
        }
        if !has_curve && import.contains("animation.core") {
            continue;
        }
        w.line(format!("import {import}"));
    }
    w.blank();

    aliases(&mut w, has_gradient);
    colors(&mut w, set);
    dimensions(&mut w, set, TokenKind::Dimension);
    dimensions(&mut w, set, TokenKind::Radius);
    numbers(&mut w, set);
    durations(&mut w, set);
    curves(&mut w, set);
    typography(&mut w, set);
    gradients(&mut w, set);

    w.finish()
}

/// A name for each token kind a prop can be declared as, past the two Compose already types. A
/// corner and a fill are a `Dp` and a `Brush` underneath; the names are what let a prop say which
/// kind it takes, so one read back from the source keeps the kind it was written with.
fn aliases(w: &mut Writer, has_gradient: bool) {
    for (kind, underlying) in [
        (TokenKind::Radius, "Dp"),
        // A length of time on Android is whole milliseconds, which is what its own
        // animations take and what the tokens are written as.
        (TokenKind::Duration, "Int"),
        (TokenKind::Gradient, "Brush"),
    ] {
        // Nothing unused: a project with no gradient never sees the brush, so it never names it.
        if kind == TokenKind::Gradient && !has_gradient {
            continue;
        }
        w.line(format!("typealias {} = {underlying}", kind.in_kotlin()));
    }
    w.blank();
}

/// One token, as a value when it is the same at every width and as a function of the class when
/// it is not. Every group goes through here, so no group quietly lacks the ability.
fn member(
    w: &mut Writer,
    set: &TokenSet,
    token: &ir::TokenRef,
    kotlin_type: &str,
    annotation: Option<&str>,
    literal: &dyn Fn(WidthClass) -> Option<String>,
) {
    if let Some(description) = set.description(token) {
        w.block_comment("/**", " * ", " */", description);
    }
    let name = TokenNames::member(token);
    if !emit::varies_by_width(set, token) {
        let Some(value) = literal(WidthClass::Compact) else {
            return;
        };
        match annotation {
            // A property has no body to annotate, so the annotation belongs to its getter:
            // Kotlin refuses `@Composable val x` and accepts `@get:Composable val x`.
            Some(annotation) => {
                w.line(format!("@get:{}", annotation.trim_start_matches('@')));
                w.line(format!("val {name}: {kotlin_type}"));
                w.indented(|w| w.line(format!("get() = {value}")));
            }
            None => w.line(format!("val {name}: {kotlin_type} = {value}")),
        }
        return;
    }
    if let Some(annotation) = annotation {
        w.line(annotation);
    }
    w.line(format!(
        "fun {name}(weftWidth: WeftWidthClass): {kotlin_type} ="
    ));
    w.indented(|w| {
        let arguments: Vec<String> = WidthClass::ALL
            .into_iter()
            .filter_map(|class| literal(class).map(|v| format!("{} = {v}", class.as_str())))
            .collect();
        w.line(format!("weftWidth.pick({})", arguments.join(", ")));
    });
}

/// Colours, each one resolved against the appearance the system reports.
/// The fills that run between colours. Each is a `Brush`, which goes wherever a colour goes.
fn gradients(w: &mut Writer, set: &TokenSet) {
    let names: Vec<_> = set.in_group(TokenKind::Gradient).cloned().collect();
    if names.is_empty() {
        return;
    }
    w.block(
        format!("object {} {{", TokenNames::group(TokenKind::Gradient)),
        "}",
        |w| {
            for token in &names {
                member(w, set, token, "Brush", None, &|class| {
                    let tokens::TokenValue::Gradient { gradient } =
                        set.get(token, class, Theme::Light)?
                    else {
                        return None;
                    };
                    let stops: Vec<String> = gradient
                        .stops
                        .iter()
                        .map(|stop| {
                            format!("{}f to {}", number(stop.position), kotlin_color(stop.color))
                        })
                        .collect();
                    // Compose reads a brush's direction from where it starts and ends, and the
                    // defaults run it down; the other two name their ends.
                    let ends = match gradient.direction {
                        tokens::Direction::Down => String::new(),
                        tokens::Direction::Across => {
                            ", start = Offset.Zero, end = Offset.Infinite.copy(y = 0f)".to_owned()
                        }
                        tokens::Direction::Diagonal => {
                            ", start = Offset.Zero, end = Offset.Infinite".to_owned()
                        }
                    };
                    Some(format!("Brush.linearGradient({}{ends})", stops.join(", ")))
                });
            }
        },
    );
    w.blank();
}

fn colors(w: &mut Writer, set: &TokenSet) {
    let names: Vec<_> = set.in_group(TokenKind::Color).cloned().collect();
    if names.is_empty() {
        return;
    }
    w.block_comment(
        "/**",
        " * ",
        " */",
        "The palette, light and dark, from the reference platform's design. ",
    );
    w.block(
        format!("object {} {{", TokenNames::group(TokenKind::Color)),
        "}",
        |w| {
            for token in &names {
                member(w, set, token, "Color", Some("@Composable"), &|class| {
                    let (light, dark) = emit::color_pair(set, token, class)?;
                    // A colour given higher-contrast forms carries them, and the device's own
                    // setting picks between the two. A colour given none keeps what it has.
                    let (light_more, dark_more) = emit::color_contrast(set, token, class);
                    let Some(light_more) = light_more.or(dark_more.map(|_| light)) else {
                        return Some(format!(
                            "if (weftIsDark()) {} else {}",
                            kotlin_color(dark),
                            kotlin_color(light)
                        ));
                    };
                    let dark_more = dark_more.unwrap_or(dark);
                    Some(format!(
                        "if (weftIsDark()) {{ if (weftMoreContrast) {} else {} }} else {{ if \
                         (weftMoreContrast) {} else {} }}",
                        kotlin_color(dark_more),
                        kotlin_color(dark),
                        kotlin_color(light_more),
                        kotlin_color(light)
                    ))
                });
            }
        },
    );
    w.blank();
}

/// A length group, in density-independent pixels.
fn dimensions(w: &mut Writer, set: &TokenSet, kind: TokenKind) {
    let names: Vec<_> = set.in_group(kind).cloned().collect();
    if names.is_empty() {
        return;
    }
    w.block(format!("object {} {{", TokenNames::group(kind)), "}", |w| {
        for token in &names {
            member(w, set, token, "Dp", None, &|class| {
                emit::dimension_at(set, token, class).map(|value| format!("{}.dp", number(value)))
            });
        }
    });
    w.blank();
}

/// Plain numbers, such as a pressed opacity.
fn numbers(w: &mut Writer, set: &TokenSet) {
    let names: Vec<_> = set.in_group(TokenKind::Number).cloned().collect();
    if names.is_empty() {
        return;
    }
    w.block(
        format!("object {} {{", TokenNames::group(TokenKind::Number)),
        "}",
        |w| {
            for token in &names {
                member(w, set, token, "Float", None, &|class| match set.get(
                    token,
                    class,
                    Theme::Light,
                ) {
                    Some(tokens::TokenValue::Number { value }) => {
                        Some(format!("{}f", number(*value)))
                    }
                    _ => None,
                });
            }
        },
    );
    w.blank();
}

/// Durations, in milliseconds, which is the unit Compose animates in.
fn curves(w: &mut Writer, set: &TokenSet) {
    let names: Vec<_> = set.in_group(TokenKind::Curve).cloned().collect();
    if names.is_empty() {
        return;
    }
    w.block(
        format!("object {} {{", TokenNames::group(TokenKind::Curve)),
        "}",
        |w| {
            for token in &names {
                member(w, set, token, "Easing", None, &|class| match set.get(
                    token,
                    class,
                    Theme::Light,
                ) {
                    Some(tokens::TokenValue::Curve { points }) => Some(format!(
                        "CubicBezierEasing({}f, {}f, {}f, {}f)",
                        number(points[0]),
                        number(points[1]),
                        number(points[2]),
                        number(points[3])
                    )),
                    _ => None,
                });
            }
        },
    );
    w.blank();
}

/// Durations, in milliseconds, which is the unit Compose animates in.
fn durations(w: &mut Writer, set: &TokenSet) {
    let names: Vec<_> = set.in_group(TokenKind::Duration).cloned().collect();
    if names.is_empty() {
        return;
    }
    w.block(
        format!("object {} {{", TokenNames::group(TokenKind::Duration)),
        "}",
        |w| {
            for token in &names {
                member(w, set, token, "Int", None, &|class| match set.get(
                    token,
                    class,
                    Theme::Light,
                ) {
                    Some(tokens::TokenValue::Duration { milliseconds }) => {
                        Some(number(*milliseconds))
                    }
                    _ => None,
                });
            }
        },
    );
    w.blank();
}

/// Text styles, each one a `TextStyle` a `Text` takes directly.
fn typography(w: &mut Writer, set: &TokenSet) {
    let names: Vec<_> = set.in_group(TokenKind::Typography).cloned().collect();
    if names.is_empty() {
        return;
    }
    w.block_comment(
        "/**",
        " * ",
        " */",
        "Text styles. The family is left to the platform wherever a token does not name one, \
         which is what keeps type native.",
    );
    w.block(
        format!("object {} {{", TokenNames::group(TokenKind::Typography)),
        "}",
        |w| {
            for token in &names {
                member(w, set, token, "TextStyle", None, &|class| {
                    let style = emit::typography_at(set, token, class)?;
                    let mut arguments = vec![
                        format!("fontSize = {}.sp", number(style.size)),
                        format!("fontWeight = FontWeight.{}", weight(style.weight.0)),
                    ];
                    if let Some(height) = style.line_height {
                        arguments.push(format!("lineHeight = {}.sp", number(height)));
                    }
                    if let Some(tracking) = style.letter_spacing {
                        arguments.push(format!("letterSpacing = {}.sp", number(tracking)));
                    }
                    Some(format!("TextStyle({})", arguments.join(", ")))
                });
            }
        },
    );
    w.blank();
    w.block_comment(
        "/**",
        " * ",
        " */",
        "The same style at another size. The family, the weight, the line height and the letter          spacing all stay the style's: only the size is the caller's, for letters that have to be          a share of something the caller sized. Taken as written rather than scaled by the          reader's own text size, because letters that have to fit a disc have to fit it.",
    );
    w.line("fun TextStyle.at(size: Dp): TextStyle = copy(fontSize = size.value.sp)");
    w.blank();
}

/// The width class, and the reader that measures the space a parent gave.
fn width(context: &SupportContext<'_>, target: &Target) -> String {
    let mut w = Writer::spaces();
    w.line(head(context, target));
    w.blank();
    w.line(format!("package {}", package(context.config)));
    w.blank();
    for import in [
        "androidx.compose.foundation.layout.BoxWithConstraints",
        "androidx.compose.foundation.layout.WindowInsets",
        "androidx.compose.foundation.layout.asPaddingValues",
        "androidx.compose.foundation.layout.safeDrawing",
        "androidx.compose.animation.core.CubicBezierEasing",
        "androidx.compose.ui.graphics.Color",
        "androidx.compose.animation.core.Easing",
        "androidx.compose.animation.core.SpringSpec",
        "androidx.compose.animation.core.spring",
        "kotlin.math.PI",
        "kotlin.math.pow",
        "android.provider.Settings",
        "androidx.compose.runtime.Composable",
        "androidx.compose.ui.platform.LocalConfiguration",
        "androidx.compose.ui.platform.LocalContext",
        "androidx.compose.ui.unit.Dp",
        "androidx.compose.ui.unit.dp",
    ] {
        w.line(format!("import {import}"));
    }
    w.blank();
    width_class(&mut w);
    w.blank();
    width_reader(&mut w);
    w.blank();
    window_width_reader(&mut w);
    w.blank();
    safe_area(&mut w);
    w.blank();
    still_preferred(&mut w);
    more_contrast(&mut w);
    w.blank();
    ease(&mut w);
    w.blank();
    focus(&mut w, context.tokens);
    w.finish()
}

/// The ring a control wears while a keyboard or a remote has it, the same accent the web's
/// focus ring takes; a project with no accent token draws none, as the web falls back to the
/// text's own colour.
fn focus(w: &mut Writer, tokens: &tokens::TokenSet) {
    let accent = ir::TokenRef::new(ir::TokenKind::Color, "accent");
    w.block_comment(
        "/**",
        " * ",
        " */",
        "The ring a control wears while a keyboard or a remote has it: the accent, two points \
         wide, the same as the web's focus ring.",
    );
    w.block("object WeftFocus {", "}", |w| {
        // A token colour follows the appearance, so it is read where a composable may read it.
        w.line("val ring: Color");
        w.indented(|w| {
            if tokens.contains(&accent) {
                w.line("@Composable get() = WeftColor.accent");
            } else {
                w.line("@Composable get() = Color.Transparent");
            }
        });
    });
}

/// The curves every target draws, so a turn eases the same on a phone of either kind and in a
/// browser: ease-in-out and ease-out as the same cubic béziers CSS and `SwiftUI` name, and the
/// spring `SwiftUI` settles a once-turn with, its response the turn's length.
fn ease(w: &mut Writer) {
    w.block_comment(
        "/**",
        " * ",
        " */",
        "The curves every Weft target draws: the cubic béziers CSS and SwiftUI call ease-in-out \
         and ease-out, and the spring a turn that goes once settles with.",
    );
    w.block("object WeftEase {", "}", |w| {
        w.line("val inOut: Easing = CubicBezierEasing(0.42f, 0f, 0.58f, 1f)");
        w.line("val out: Easing = CubicBezierEasing(0f, 0f, 0.58f, 1f)");
        w.blank();
        w.line("/** A spring with a damping fraction of 0.58 whose response is `millis`. */");
        w.block("fun settle(millis: Int): SpringSpec<Float> {", "}", |w| {
            w.line("val seconds = millis.coerceAtLeast(1) / 1000f");
            w.line("return spring(dampingRatio = 0.58f, stiffness = (2f * PI.toFloat() / seconds).pow(2))");
        });
    });
}

/// Whether the person using the device asked for more contrast between a word and its ground.
fn more_contrast(w: &mut Writer) {
    w.block_comment(
        "/**",
        " * ",
        " */",
        "Whether the person using this device asked for more contrast between what is written \
         and what it is written on. Android keeps it as a secure setting rather than a \
         configuration the layout is given, which is why it is read rather than observed; a \
         change takes on the next drawing, as it does for every other setting read here.",
    );
    w.line("val weftMoreContrast: Boolean");
    w.indented(|w| {
        w.line("@Composable get() {");
        w.indented(|w| {
            w.line("val resolver = LocalContext.current.contentResolver");
            w.line(
                "return Settings.Secure.getInt(resolver, \"high_text_contrast_enabled\", 0) == 1",
            );
        });
        w.line("}");
    });
}

/// Whether the person using the device asked for less movement. Weft carries motion, so it
/// carries the setting that governs it, and this is the platform answering.
fn still_preferred(w: &mut Writer) {
    w.block_comment(
        "/**",
        " * ",
        " */",
        "Whether the person using this device asked for less movement. Android says it by scaling \
         every transition to nothing, which is what is read here.",
    );
    w.line("val weftStillPreferred: Boolean");
    w.indented(|w| {
        w.line("@Composable get() {");
        w.indented(|w| {
            w.line("val resolver = LocalContext.current.contentResolver");
            w.line("return Settings.Global.getFloat(");
            w.indented(|w| {
                w.line("resolver,");
                w.line("Settings.Global.TRANSITION_ANIMATION_SCALE,");
                w.line("1f,");
            });
            w.line(") == 0f");
        });
        w.line("}");
    });
}

/// What the device itself takes at the top and the bottom of the screen: the status bar and the
/// cutout above, the gesture bar below. A component that runs to the edge of a phone asks for it
/// by name, and this is the platform answering.
fn safe_area(w: &mut Writer) {
    w.block_comment(
        "/**",
        " * ",
        " */",
        "The room the device takes at the top of the screen. Read from the window's own insets, so \
         a cutout, a status bar and a gesture bar are all accounted for.",
    );
    w.line("val weftSafeTop: Dp");
    w.indented(|w| {
        w.line(
            "@Composable get() = WindowInsets.safeDrawing.asPaddingValues().calculateTopPadding()",
        );
    });
    w.blank();
    w.block_comment(
        "/**",
        " * ",
        " */",
        "The room the device takes at the bottom of the screen.",
    );
    w.line("val weftSafeBottom: Dp");
    w.indented(|w| {
        w.line(
            "@Composable get() = WindowInsets.safeDrawing.asPaddingValues().calculateBottomPadding()",
        );
    });
}

/// The five classes, and the value picker every responsive value goes through.
fn width_class(w: &mut Writer) {
    w.block_comment(
        "/**",
        " * ",
        " */",
        "How much width a view has been given. One set of five classes on every platform, in \
         density-independent pixels here, so a component behaves the same full screen on a phone \
         and in a narrow pane on a tablet.",
    );
    w.block(
        "enum class WeftWidthClass(val minWidthDp: Int) {",
        "}",
        |w| {
            let entries: Vec<String> = WidthClass::ALL
                .into_iter()
                .map(|class| {
                    format!(
                        "{}({})",
                        emit::upper_camel(class.as_str()),
                        class.min_width()
                    )
                })
                .collect();
            w.line(format!("{};", entries.join(", ")));
            w.blank();
            w.block_comment(
                "/**",
                " * ",
                " */",
                "The value written for this class, or the nearest smaller one that has a value. A \
             value written only for a wide class still draws on a phone rather than vanishing.",
            );
            let parameters: Vec<String> = WidthClass::ALL
                .into_iter()
                .map(|class| format!("{}: T? = null", class.as_str()))
                .collect();
            w.line(format!("fun <T> pick({}): T {{", parameters.join(", ")));
            w.indented(|w| {
                let pairs: Vec<String> = WidthClass::ALL
                    .into_iter()
                    .map(|class| {
                        format!(
                            "{} to {}",
                            emit::upper_camel(class.as_str()),
                            class.as_str()
                        )
                    })
                    .collect();
                w.line(format!("val values = listOf({})", pairs.join(", ")));
                w.line("// At or below this class, largest first; then the smallest written.");
                w.line("values.reversed()");
                w.indented(|w| {
                    w.line(
                        ".firstOrNull { (candidate, value) -> candidate <= this && value != null }",
                    );
                    w.line("?.second");
                    w.line("?.let { return it }");
                });
                w.line("values.firstNotNullOfOrNull { it.second }?.let { return it }");
                w.line("error(\"WeftWidthClass.pick was given no value at all\")");
            });
            w.line("}");
            w.blank();
            w.block("companion object {", "}", |w| {
                w.block_comment("/**", " * ", " */", "The class a width falls in. ");
                w.block("fun of(width: Dp): WeftWidthClass {", "}", |w| {
                    w.line("val dp = width.value.toInt()");
                    w.line("return when {");
                    w.indented(|w| {
                        for class in WidthClass::ALL {
                            match class.max_width() {
                                Some(max) => w.line(format!(
                                    "dp <= {max} -> {}",
                                    emit::upper_camel(class.as_str())
                                )),
                                None => {
                                    w.line(format!(
                                        "else -> {}",
                                        emit::upper_camel(class.as_str())
                                    ));
                                }
                            }
                        }
                    });
                    w.line("}");
                });
            });
        },
    );
}

/// The reader that hands a width class to its content.
fn width_reader(w: &mut Writer) {
    w.block_comment(
        "/**",
        " * ",
        " */",
        "Measures the width a parent gave and hands its class to the content. Container width is \
         the default, so a component adapts to the space it has rather than to the screen.",
    );
    w.line("@Composable");
    w.block(
        "fun WeftWidthReader(content: @Composable (WeftWidthClass) -> Unit) {",
        "}",
        |w| {
            w.block("BoxWithConstraints {", "}", |w| {
                w.line("content(WeftWidthClass.of(maxWidth))");
            });
        },
    );
}

/// The reader for the window's width, which a component asks for by name.
///
/// The configuration carries the window in density-independent units and recomposes when it
/// changes, so a rotation or a resized window moves the class on its own.
fn window_width_reader(w: &mut Writer) {
    w.block_comment(
        "/**",
        " * ",
        " */",
        "Hands the class of the window's width to the content. A component asks for this instead \
         of the parent's width when it adapts to the device rather than to the space it was \
         given.",
    );
    w.line("@Composable");
    w.block(
        "fun WeftWindowWidthReader(content: @Composable (WeftWidthClass) -> Unit) {",
        "}",
        |w| {
            w.line("val configuration = LocalConfiguration.current");
            w.line("content(WeftWidthClass.of(configuration.screenWidthDp.dp))");
        },
    );
}

/// What the views a target needs import, in the order Kotlin reads them back.
const VIEW_IMPORTS: &[&str] = &[
    "androidx.compose.animation.core.LinearEasing",
    "androidx.compose.foundation.layout.Arrangement",
    "androidx.compose.foundation.layout.ExperimentalLayoutApi",
    "androidx.compose.foundation.layout.FlowRow",
    "androidx.compose.foundation.layout.FlowRowScope",
    "androidx.compose.foundation.layout.fillMaxWidth",
    "androidx.compose.animation.core.animateFloat",
    "androidx.compose.animation.core.infiniteRepeatable",
    "androidx.compose.animation.core.rememberInfiniteTransition",
    "androidx.compose.animation.core.tween",
    "androidx.compose.foundation.Canvas",
    "androidx.compose.foundation.Image",
    "androidx.compose.foundation.isSystemInDarkTheme",
    "androidx.compose.runtime.Composable",
    "androidx.compose.runtime.CompositionLocalProvider",
    "androidx.compose.runtime.compositionLocalOf",
    "androidx.compose.ui.Modifier",
    "androidx.compose.ui.draw.drawBehind",
    "androidx.compose.ui.geometry.CornerRadius",
    "androidx.compose.ui.geometry.Offset",
    "androidx.compose.ui.geometry.Size",
    "androidx.compose.ui.graphics.Color",
    "androidx.compose.ui.graphics.PathEffect",
    "androidx.compose.ui.graphics.StrokeCap",
    "androidx.compose.ui.graphics.drawscope.Stroke",
    "androidx.compose.ui.layout.ContentScale",
    "androidx.compose.ui.res.painterResource",
    "androidx.compose.ui.unit.Dp",
    "androidx.compose.ui.unit.dp",
];

/// The theme, the image and the appearance helper.
fn views(context: &SupportContext<'_>, target: &Target) -> String {
    let mut w = Writer::spaces();
    w.line(head(context, target));
    w.blank();
    w.line(format!("package {}", package(context.config)));
    w.blank();
    for import in VIEW_IMPORTS {
        w.line(format!("import {import}"));
    }
    w.blank();

    dashed_border(&mut w);
    w.blank();

    w.block_comment(
        "/**",
        " * ",
        " */",
        "The appearance in force. A preview sets it explicitly; everywhere else it follows the \
         system, so a change of appearance while the app is running is picked up.",
    );
    w.line("private val WeftDark = compositionLocalOf<Boolean?> { null }");
    w.blank();
    w.line("@Composable");
    w.line("internal fun weftIsDark(): Boolean = WeftDark.current ?: isSystemInDarkTheme()");
    w.blank();
    w.block_comment(
        "/**",
        " * ",
        " */",
        "Pins the appearance for everything inside it. ",
    );
    w.line("@Composable");
    w.block(
        "fun WeftTheme(dark: Boolean? = null, content: @Composable () -> Unit) {",
        "}",
        |w| {
            w.block(
                "CompositionLocalProvider(WeftDark provides dark) {",
                "}",
                |w| {
                    w.line("content()");
                },
            );
        },
    );
    w.blank();

    w.block_comment(
        "/**",
        " * ",
        " */",
        "How a picture fills the space it is given. ",
    );
    w.line("enum class WeftFit { Fill, Fit }");
    w.blank();
    w.block_comment(
        "/**",
        " * ",
        " */",
        "A picture from a URL or from the resources, so one primitive covers both. A URL needs a \
         loader the app chooses, which is what `weftImageLoader` is for.",
    );
    w.line("@Composable");
    w.line("fun WeftImage(");
    w.indented(|w| {
        w.line("url: String? = null,");
        w.line("name: String? = null,");
        w.line("contentDescription: String? = null,");
        w.line("fit: WeftFit = WeftFit.Fill,");
        w.line("modifier: Modifier = Modifier,");
    });
    w.line(") {");
    w.indented(|w| {
        w.line("val scale = if (fit == WeftFit.Fill) ContentScale.Crop else ContentScale.Fit");
        w.line("when {");
        w.indented(|w| {
            w.line("url != null -> weftImageLoader(url, contentDescription, scale, modifier)");
            w.line("name != null -> Image(");
            w.indented(|w| {
                w.line("painter = painterResource(weftResource(name)),");
                w.line("contentDescription = contentDescription,");
                w.line("contentScale = scale,");
                w.line("modifier = modifier,");
            });
            w.line(")");
        });
        w.line("}");
    });
    w.line("}");
    w.blank();
    progress(&mut w);
    w.blank();
    flow(&mut w);

    w.finish()
}

/// A row whose children wrap at its edge. Compose has one behind an opt-in, which is taken here
/// once rather than in every component that wraps.
fn flow(w: &mut Writer) {
    w.block_comment(
        "/**",
        " * ",
        " */",
        "A row whose children wrap at its edge, like words in a paragraph. It takes the width it \
         is offered, as the other two targets do: hugging its words it sat centred inside a \
         bubble that fills its lane, and every line read as centred text.",
    );
    w.line("@OptIn(ExperimentalLayoutApi::class)");
    w.line("@Composable");
    w.block(
        "fun WeftFlow(spacing: Dp = 0.dp, modifier: Modifier = Modifier, content: @Composable \
         FlowRowScope.() -> Unit) {",
        "}",
        |w| {
            w.line("FlowRow(");
            w.indented(|w| {
                w.line("modifier = modifier.fillMaxWidth(),");
                w.line("horizontalArrangement = Arrangement.spacedBy(spacing),");
                w.line("verticalArrangement = Arrangement.spacedBy(spacing),");
                w.line("content = content,");
            });
            w.line(")");
        },
    );
}

/// The waiting mark, the same on every target.
fn progress(w: &mut Writer) {
    w.block_comment(
        "/**",
        " * ",
        " */",
        "A mark that something is being waited on, the same on every target: three quarters of a \
         ring, two points wide with round ends, going round once every 800 milliseconds in the \
         colour it is given. It keeps turning when animations are scaled away, because a wait that \
         stood still would read as a stall.",
    );
    w.line("@Composable");
    w.block(
        "fun WeftProgress(color: Color, modifier: Modifier = Modifier) {",
        "}",
        |w| {
            w.line("val turning = rememberInfiniteTransition(label = \"weftProgress\")");
            w.line("val angle = turning.animateFloat(");
            w.indented(|w| {
                w.line("initialValue = 0f,");
                w.line("targetValue = 360f,");
                w.line("animationSpec = infiniteRepeatable(tween(800, easing = LinearEasing)),");
                w.line("label = \"angle\",");
            });
            w.line(")");
            w.block("Canvas(modifier) {", "}", |w| {
                w.line("val stroke = 2.dp.toPx()");
                w.line("drawArc(");
                w.indented(|w| {
                    w.line("color = color,");
                    w.line("startAngle = angle.value,");
                    w.line("sweepAngle = 270f,");
                    w.line("useCenter = false,");
                    w.line("topLeft = Offset(stroke / 2, stroke / 2),");
                    w.line("size = Size(size.width - stroke, size.height - stroke),");
                    w.line("style = Stroke(width = stroke, cap = StrokeCap.Round),");
                });
                w.line(")");
            });
        },
    );
}

/// The header every support file carries.
fn head(context: &SupportContext<'_>, target: &Target) -> String {
    header(
        "//",
        std::path::Path::new("weft.config"),
        context.weft_version,
        target,
    )
    .trim_end()
    .to_owned()
}

/// A colour as a Compose literal.
fn kotlin_color(color: Color) -> String {
    format!(
        "Color(0x{:02X}{:02X}{:02X}{:02X})",
        color.alpha, color.red, color.green, color.blue
    )
}

/// The `FontWeight` member a numeric weight names.
fn weight(value: u16) -> &'static str {
    match value {
        0..=149 => "Thin",
        150..=249 => "ExtraLight",
        250..=349 => "Light",
        350..=449 => "Normal",
        450..=549 => "Medium",
        550..=649 => "SemiBold",
        650..=749 => "Bold",
        750..=849 => "ExtraBold",
        _ => "Black",
    }
}

/// The interface the application implements for everything its components ask it to do.
///
/// A capability is a call, not a view. The signature is written here and the body is the
/// application's, so the call site is checked by the Kotlin compiler like any other — no bridge, no
/// string-keyed lookup, and no JSON for a call that never leaves the device.
pub fn capabilities(context: &SupportContext<'_>, target: &Target) -> String {
    let mut w = Writer::spaces();
    w.line(head(context, target));
    w.blank();
    w.line(format!("package {}", package(context.config)));
    w.blank();

    // A capability answers with the application's own types, so the file names what it names. A
    // module that is not a Kotlin package — a JavaScript one, say — means the type is already in
    // the app's own package and needs no import.
    let named = context
        .config
        .models
        .module(&Target::known(Target::ANDROID))
        .unwrap_or_default()
        .trim();
    let is_package = !named.is_empty()
        && named
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '.');
    if is_package {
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
        for model in &models {
            w.line(format!("import {named}.{model}"));
        }
        if !models.is_empty() {
            w.blank();
        }
    }

    // Each failure is a case the application answers with, so a caller handles what can actually
    // happen rather than catching anything at all.
    for name in context.capabilities.names() {
        let Some(capability) = context.capabilities.get(name) else {
            continue;
        };
        if capability.fails.is_empty() {
            continue;
        }
        w.comment(
            "/** ",
            &format!("What {name} can answer with when it cannot. */"),
        );
        w.block(
            format!("sealed class {name}Problem : Exception() {{"),
            "}",
            |w| {
                for case in &capability.fails {
                    w.line(format!(
                        "data object {} : {name}Problem()",
                        emit::upper_camel(case)
                    ));
                }
            },
        );
        w.blank();
    }

    w.line("/**");
    w.comment(
        " * ",
        "Everything this project's components ask the application to do. One interface, \
         implemented once, handed to whatever needs it.",
    );
    w.line(" */");
    w.block("interface WeftCapabilities {", "}", |w| {
        for (at, name) in context.capabilities.names().enumerate() {
            let Some(capability) = context.capabilities.get(name) else {
                continue;
            };
            if at > 0 {
                w.blank();
            }
            w.line("/**");
            w.comment(" * ", &capability.doc);
            w.line(" */");
            w.line(signature(name, capability));
        }
    });
    w.finish()
}

/// One capability as the Kotlin an interface declares.
fn signature(name: &str, capability: &pass::Capability) -> String {
    let parameters: Vec<String> = capability
        .takes
        .iter()
        .map(|parameter| {
            format!(
                "{}: {}",
                emit::kotlin_safe(&parameter.name),
                kotlin_of(&parameter.takes).unwrap_or_else(|| "String".to_owned())
            )
        })
        .collect();
    let gives = capability
        .gives
        .as_deref()
        .and_then(kotlin_of)
        .map_or(String::new(), |ty| format!(": {ty}"));
    // Anything that can be given up on suspends: a coroutine is where Kotlin puts cancellation,
    // and a call that cannot be cancelled has no business suspending.
    let shape = if capability.cancellable {
        "suspend "
    } else {
        ""
    };
    format!(
        "{shape}fun {}({}){gives}",
        emit::lower_camel(name),
        parameters.join(", ")
    )
}

/// A declared type as Kotlin, or nothing where there is nothing to write.
fn kotlin_of(written: &str) -> Option<String> {
    pass::read_type(written).map(|ty| crate::kotlin_type(&ty))
}

/// The model a type names, however deep it is wrapped.
fn model_name(ty: &ir::Type) -> Option<String> {
    match ty {
        ir::Type::Model { name, .. } => Some(name.clone()),
        ir::Type::List { of } | ir::Type::Optional { of } => model_name(of),
        _ => None,
    }
}

/// An edge drawn in dashes, which says the shape of something that is not there yet.
///
/// Compose's own border is solid, so a dashed one is drawn: it is the one place a target needs
/// more than a modifier, and it is written here rather than into every component that asks.
fn dashed_border(w: &mut Writer) {
    w.block_comment(
        "/**",
        " * ",
        " */",
        "An edge drawn in dashes of the given length, in the same shape the corners have. A solid \
         edge says a thing is there; a dashed one says the shape of what is coming.",
    );
    w.line("fun Modifier.weftDashedBorder(");
    w.indented(|w| {
        w.line("width: Dp,");
        w.line("colour: Color,");
        w.line("corner: Dp,");
        w.line("dash: Dp,");
    });
    w.line("): Modifier = drawBehind {");
    w.indented(|w| {
        w.line("val line = width.toPx()");
        w.line("val step = dash.toPx()");
        w.line("drawRoundRect(");
        w.indented(|w| {
            w.line("color = colour,");
            w.line("cornerRadius = CornerRadius(corner.toPx()),");
            w.line("style = Stroke(");
            w.indented(|w| {
                w.line("width = line,");
                w.line("pathEffect = PathEffect.dashPathEffect(floatArrayOf(step, step)),");
            });
            w.line("),");
        });
        w.line(")");
    });
    w.line("}");
}
