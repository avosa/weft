//! The files a project needs once: the tokens, the width reader and the image view.
//!
//! All of it is generated Swift. Nothing here is a library an app depends on, and nothing here
//! runs an interpreter: it is the same source a team would write by hand for these three jobs.

use emit::{TokenNames, Writer, header, number, quoted};
use ir::{Target, Theme, TokenKind, WidthClass};
use plugin::{Generated, SupportContext};
use tokens::{Color, TokenSet};

/// Every support file, in the order a reader would meet them.
pub fn files(context: &SupportContext<'_>, target: &Target) -> Vec<Generated> {
    let mut out = vec![
        Generated::new("WeftTokens.swift", tokens(context, target)),
        Generated::new("WeftWidth.swift", width(context, target)),
        Generated::new("WeftSupport.swift", views(context, target)),
    ];
    // A project that asks the application for nothing needs no protocol to implement.
    if !context.capabilities.is_empty() {
        out.push(Generated::new(
            "WeftCapabilities.swift",
            capabilities(context, target),
        ));
    }
    out
}

/// The design tokens, as enums whose members are the names a designer wrote.
fn tokens(context: &SupportContext<'_>, target: &Target) -> String {
    let set = context.tokens;
    let mut w = Writer::spaces();
    w.line(head(context, target));
    w.line("import SwiftUI");
    w.blank();

    aliases(&mut w);
    colors(&mut w, set);
    dimensions(&mut w, set, TokenKind::Dimension);
    dimensions(&mut w, set, TokenKind::Radius);
    numbers(&mut w, set);
    durations(&mut w, set);
    typography(&mut w, set);
    gradients(&mut w, set);
    curves(&mut w, set);

    w.finish()
}

/// The curves a design names, each as the four numbers of its bézier.
fn curves(w: &mut Writer, set: &TokenSet) {
    let names: Vec<_> = set.in_group(TokenKind::Curve).cloned().collect();
    if names.is_empty() {
        return;
    }
    bezier(w);
    w.block(
        format!("public enum {} {{", TokenNames::group(TokenKind::Curve)),
        "}",
        |w| {
            for token in &names {
                member(w, set, token, "WeftBezier", &|class| match set.get(
                    token,
                    class,
                    Theme::Light,
                ) {
                    Some(tokens::TokenValue::Curve { points }) => Some(format!(
                        "WeftBezier({}, {}, {}, {})",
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

/// The four numbers of a curve, and the animation they make at a length of time.
fn bezier(w: &mut Writer) {
    w.comment(
        "/// ",
        "A curve a design names, as the two control points of a cubic bézier. The same four \
         numbers reach Compose as an easing and the browser as `cubic-bezier`, so a change \
         follows one curve on every target.",
    );
    w.block("public struct WeftBezier: Sendable {", "}", |w| {
        w.line("public let x1: Double");
        w.line("public let y1: Double");
        w.line("public let x2: Double");
        w.line("public let y2: Double");
        w.blank();
        w.block(
            "public init(_ x1: Double, _ y1: Double, _ x2: Double, _ y2: Double) {",
            "}",
            |w| {
                for name in ["x1", "y1", "x2", "y2"] {
                    w.line(format!("self.{name} = {name}"));
                }
            },
        );
        w.blank();
        w.comment(
            "/// ",
            "This curve over a length of time, which is the seconds a duration token carries.",
        );
        w.block(
            "public func over(_ seconds: Double) -> Animation {",
            "}",
            |w| {
                w.line(".timingCurve(x1, y1, x2, y2, duration: seconds)");
            },
        );
    });
    w.blank();
}

/// A name for each token kind a prop can be declared as. A measurement and a fill are a
/// `CGFloat` and a `LinearGradient` underneath; the names are what let a prop say which kind it
/// takes, so one read back from the source keeps the kind it was written with.
fn aliases(w: &mut Writer) {
    for kind in [
        TokenKind::Dimension,
        TokenKind::Radius,
        TokenKind::Duration,
        TokenKind::Gradient,
    ] {
        let underlying = match kind {
            TokenKind::Gradient => "LinearGradient",
            TokenKind::Duration => "Double",
            _ => "CGFloat",
        };
        w.line(format!(
            "public typealias {} = {underlying}",
            kind.in_swift()
        ));
    }
    w.blank();
}

/// One token, as a constant when its value is the same at every width and as a function of the
/// width class when it is not.
///
/// Every group goes through here, so a designer who varies one token by width never has to think
/// about which groups support it.
fn member(
    w: &mut Writer,
    set: &TokenSet,
    token: &ir::TokenRef,
    swift_type: &str,
    literal: &dyn Fn(WidthClass) -> Option<String>,
) {
    if let Some(description) = set.description(token) {
        w.comment("/// ", description);
    }
    let name = TokenNames::member(token);
    if !emit::varies_by_width(set, token) {
        let Some(value) = literal(WidthClass::Compact) else {
            return;
        };
        crate::wrap::declare(
            w,
            &format!("public static let {name}: {swift_type} = "),
            &value,
        );
        return;
    }
    w.line(format!(
        "public static func {name}(_ weftWidth: WeftWidthClass) -> {swift_type} {{"
    ));
    w.indented(|w| {
        let arguments: Vec<String> = WidthClass::ALL
            .into_iter()
            .filter_map(|class| literal(class).map(|value| format!("{}: {value}", class.as_str())))
            .collect();
        w.line(format!("weftWidth.pick({})", arguments.join(", ")));
    });
    w.line("}");
}

/// Colours, each one a pair, because every colour is reasoned about in light and dark.
fn colors(w: &mut Writer, set: &TokenSet) {
    let names: Vec<_> = set.in_group(TokenKind::Color).cloned().collect();
    if names.is_empty() {
        return;
    }
    w.comment(
        "/// ",
        "The palette, light and dark, from the reference platform's design.",
    );
    w.block(
        format!("public enum {} {{", TokenNames::group(TokenKind::Color)),
        "}",
        |w| {
            for token in &names {
                member(w, set, token, "Color", &|class| {
                    let (light, dark) = emit::color_pair(set, token, class)?;
                    // A colour given higher-contrast forms carries them; the platform picks
                    // by the reader's setting, and a missing form keeps its base.
                    let (light_more, dark_more) = emit::color_contrast(set, token, class);
                    if light_more.is_some() || dark_more.is_some() {
                        return Some(format!(
                            "Color(light: {}, dark: {}, lightContrast: {}, darkContrast: {})",
                            swift_color(light),
                            swift_color(dark),
                            swift_color(light_more.unwrap_or(light)),
                            swift_color(dark_more.unwrap_or(dark))
                        ));
                    }
                    Some(format!(
                        "Color(light: {}, dark: {})",
                        swift_color(light),
                        swift_color(dark)
                    ))
                });
            }
        },
    );
    w.blank();
}

/// The fills that run between colours. Each is a `LinearGradient`, which is a shape style, so it
/// goes wherever a colour goes.
fn gradients(w: &mut Writer, set: &TokenSet) {
    let names: Vec<_> = set.in_group(TokenKind::Gradient).cloned().collect();
    if names.is_empty() {
        return;
    }
    w.block(
        format!("public enum {} {{", TokenNames::group(TokenKind::Gradient)),
        "}",
        |w| {
            for token in &names {
                member(w, set, token, "LinearGradient", &|class| {
                    let tokens::TokenValue::Gradient { gradient } =
                        set.get(token, class, Theme::Light)?
                    else {
                        return None;
                    };
                    let (start, end) = match gradient.direction {
                        tokens::Direction::Down => (".top", ".bottom"),
                        tokens::Direction::Across => (".leading", ".trailing"),
                        tokens::Direction::Diagonal => (".topLeading", ".bottomTrailing"),
                    };
                    let stops: Vec<String> = gradient
                        .stops
                        .iter()
                        .map(|stop| {
                            format!(
                                ".init(color: {}, location: {})",
                                swift_color(stop.color),
                                number(stop.position)
                            )
                        })
                        .collect();
                    Some(format!(
                        "LinearGradient(stops: [{}], startPoint: {start}, endPoint: {end})",
                        stops.join(", ")
                    ))
                });
            }
        },
    );
    w.blank();
}

/// A length group, in density-independent points.
fn dimensions(w: &mut Writer, set: &TokenSet, kind: TokenKind) {
    let names: Vec<_> = set.in_group(kind).cloned().collect();
    if names.is_empty() {
        return;
    }
    w.block(
        format!("public enum {} {{", TokenNames::group(kind)),
        "}",
        |w| {
            for token in &names {
                member(w, set, token, "CGFloat", &|class| {
                    emit::dimension_at(set, token, class).map(number)
                });
            }
        },
    );
    w.blank();
}

/// Plain numbers, such as a pressed opacity.
fn numbers(w: &mut Writer, set: &TokenSet) {
    let names: Vec<_> = set.in_group(TokenKind::Number).cloned().collect();
    if names.is_empty() {
        return;
    }
    w.block(
        format!("public enum {} {{", TokenNames::group(TokenKind::Number)),
        "}",
        |w| {
            for token in &names {
                member(
                    w,
                    set,
                    token,
                    "Double",
                    &|class| match set.get(token, class, Theme::Light) {
                        Some(tokens::TokenValue::Number { value }) => Some(number(*value)),
                        _ => None,
                    },
                );
            }
        },
    );
    w.blank();
}

/// Durations, in seconds, which is the unit `SwiftUI` animates in.
fn durations(w: &mut Writer, set: &TokenSet) {
    let names: Vec<_> = set.in_group(TokenKind::Duration).cloned().collect();
    if names.is_empty() {
        return;
    }
    w.block(
        format!("public enum {} {{", TokenNames::group(TokenKind::Duration)),
        "}",
        |w| {
            for token in &names {
                member(w, set, token, "TimeInterval", &|class| match set.get(
                    token,
                    class,
                    Theme::Light,
                ) {
                    Some(tokens::TokenValue::Duration { milliseconds }) => {
                        Some(number(milliseconds / 1000.0))
                    }
                    _ => None,
                });
            }
        },
    );
    w.blank();
}

/// Text styles, each one a value the `weftType` modifier applies.
fn typography(w: &mut Writer, set: &TokenSet) {
    let names: Vec<_> = set.in_group(TokenKind::Typography).cloned().collect();
    if names.is_empty() {
        return;
    }
    w.comment(
        "/// ",
        "Text styles. The family is left to the platform wherever a token does not name one, \
         which is what keeps type native.",
    );
    w.block(
        format!(
            "public enum {} {{",
            TokenNames::group(TokenKind::Typography)
        ),
        "}",
        |w| {
            for token in &names {
                member(w, set, token, "WeftTextStyle", &|class| {
                    let style = emit::typography_at(set, token, class)?;
                    let family = style
                        .families
                        .first()
                        .map(|family| format!("family: {}, ", quoted(family)))
                        .unwrap_or_default();
                    let line_height = style
                        .line_height
                        .map(|value| format!(", lineHeight: {}", number(value)))
                        .unwrap_or_default();
                    let tracking = style
                        .letter_spacing
                        .map(|value| format!(", tracking: {}", number(value)))
                        .unwrap_or_default();
                    Some(format!(
                        "WeftTextStyle({family}size: {}, weight: .{}{line_height}{tracking})",
                        number(style.size),
                        swift_weight(style.weight)
                    ))
                });
            }
        },
    );
    w.blank();
}

/// The width class, and the reader that keeps the real width iOS throws away.
fn width(context: &SupportContext<'_>, target: &Target) -> String {
    let mut w = Writer::spaces();
    w.line(head(context, target));
    w.line("import Combine");
    w.line("import SwiftUI");
    // The window's width comes from the scene, which is UIKit's to report. A package that also
    // builds for macOS compiles this file there, where there is no UIKit at all.
    w.line("#if canImport(UIKit)");
    w.line("import UIKit");
    w.line("#elseif canImport(AppKit)");
    w.line("import AppKit");
    w.line("#endif");
    w.blank();
    width_class(&mut w);
    w.blank();
    width_key(&mut w);
    w.blank();
    width_reader(&mut w);
    w.blank();
    window_width_reader(&mut w);
    w.blank();
    safe_area(&mut w);
    w.blank();
    still_preferred(&mut w);
    w.finish()
}

/// Whether the person using the device asked for less movement. Weft carries motion, so it
/// carries the setting that governs it, and this is the platform answering.
fn still_preferred(w: &mut Writer) {
    w.comment(
        "/// ",
        "Whether the person using this device asked for less movement, which every animation \
         Weft writes reads before it runs.",
    );
    w.line("@MainActor public var weftStillPreferred: Bool {");
    w.indented(|w| {
        w.line("#if canImport(UIKit)");
        w.line("UIAccessibility.isReduceMotionEnabled");
        w.line("#else");
        w.line("false");
        w.line("#endif");
    });
    w.line("}");
}

/// What the device itself takes at the top and the bottom of the screen: the notch, the status
/// bar, the home indicator. A component that runs to the edge of a phone asks for it by name, and
/// this is the platform answering.
fn safe_area(w: &mut Writer) {
    w.comment(
        "/// ",
        "The room the device takes at the top of the screen, in points. Read from the active \
         scene, because a component is drawn inside a window rather than inside a screen.",
    );
    w.line("@MainActor public var weftSafeTop: CGFloat {");
    w.indented(|w| {
        w.line("#if canImport(UIKit)");
        w.line("weftKeyWindow?.safeAreaInsets.top ?? 0");
        w.line("#else");
        w.line("0");
        w.line("#endif");
    });
    w.line("}");
    w.blank();
    w.comment(
        "/// ",
        "The room the device takes at the bottom of the screen, in points.",
    );
    w.line("@MainActor public var weftSafeBottom: CGFloat {");
    w.indented(|w| {
        w.line("#if canImport(UIKit)");
        w.line("weftKeyWindow?.safeAreaInsets.bottom ?? 0");
        w.line("#else");
        w.line("0");
        w.line("#endif");
    });
    w.line("}");
    w.blank();
    w.line("#if canImport(UIKit)");
    w.comment(
        "/// ",
        "The window a component is being drawn in, which is where the insets live.",
    );
    w.line("@MainActor private var weftKeyWindow: UIWindow? {");
    w.indented(|w| {
        w.line("UIApplication.shared.connectedScenes");
        w.indented(|w| {
            w.line(".compactMap { $0 as? UIWindowScene }");
            w.line(".first { $0.activationState == .foregroundActive }?");
            w.line(".keyWindow");
        });
    });
    w.line("}");
    w.line("#endif");
}

/// The five classes, the width they are read from, and the value picker.
fn width_class(w: &mut Writer) {
    w.comment(
        "/// ",
        "How much width a view has been given. One set of five classes on every platform, in \
         points here, so a component behaves the same full screen on a phone and in a narrow \
         sidebar on a Mac.",
    );
    w.block(
        "public enum WeftWidthClass: Int, CaseIterable, Sendable {",
        "}",
        |w| {
            for class in WidthClass::ALL {
                w.line(format!("case {} = {}", class.as_str(), class.min_width()));
            }
            w.blank();
            w.comment("/// ", "The class a width in points falls in.");
            w.block(
                "public static func of(width: CGFloat) -> WeftWidthClass {",
                "}",
                |w| {
                    w.line("switch width {");
                    for class in WidthClass::ALL {
                        match class.max_width() {
                            Some(max) => {
                                w.line(format!("case ..<{}: return .{}", max + 1, class.as_str()));
                            }
                            None => w.line(format!("default: return .{}", class.as_str())),
                        }
                    }
                    w.line("}");
                },
            );
            w.blank();
            w.comment(
                "/// ",
                "The value written for this class, or the nearest smaller one that has a value. A \
             value written only for a wide class still draws on a phone rather than vanishing.",
            );
            let parameters: Vec<String> = WidthClass::ALL
                .into_iter()
                .map(|class| format!("{}: T? = nil", class.as_str()))
                .collect();
            crate::wrap::block(
                w,
                &format!("public func pick<T>({}) -> T {{", parameters.join(", ")),
                "}",
                |w| {
                    w.line("let values: [(WeftWidthClass, T?)] = [");
                    w.indented(|w| {
                        for class in WidthClass::ALL {
                            w.line(format!("(.{}, {}),", class.as_str(), class.as_str()));
                        }
                    });
                    w.line("]");
                    w.line("// At or below this class, largest first; then the smallest written.");
                    w.line("for (candidate, value) in values.reversed()");
                    w.indented(|w| {
                        w.line("where candidate.rawValue <= rawValue {");
                    });
                    w.indented(|w| {
                        w.line("if let value { return value }");
                    });
                    w.line("}");
                    w.line("for (_, value) in values {");
                    w.indented(|w| w.line("if let value { return value }"));
                    w.line("}");
                    w.line(
                        "preconditionFailure(\"WeftWidthClass.pick was given no value at all\")",
                    );
                },
            );
        },
    );
}

/// The width a parent gave, carried up from behind the content.
fn width_key(w: &mut Writer) {
    w.comment(
        "/// ",
        "The width read behind a component, which its class is taken from.",
    );
    w.block("public struct WeftWidthKey: PreferenceKey {", "}", |w| {
        w.line("public static let defaultValue: CGFloat = 0");
        w.blank();
        w.block(
            "public static func reduce(value: inout CGFloat, nextValue: () -> CGFloat) {",
            "}",
            |w| w.line("value = max(value, nextValue())"),
        );
    });
}

/// The reader that turns a parent's width into a class and hands it to the content.
fn width_reader(w: &mut Writer) {
    w.comment(
        "/// ",
        "Reads the width a parent gave, and hands its class to the content. Container width is \
         the default, so a component adapts to the space it has rather than to the screen.",
    );
    w.block(
        "public struct WeftWidthReader<Content: View>: View {",
        "}",
        |w| {
            w.line("private let content: (WeftWidthClass) -> Content");
            w.blank();
            w.block(
                "public init(@ViewBuilder content: @escaping (WeftWidthClass) -> Content) {",
                "}",
                |w| w.line("self.content = content"),
            );
            w.blank();
            w.line("@State private var wide: CGFloat = 0");
            w.blank();
            // The width is read behind the content, not around it: a reader wrapped around a
            // component has no height of its own, so every component asking for a width class
            // collapsed wherever a parent sized itself to what it held.
            w.block("public var body: some View {", "}", |w| {
                w.line("content(WeftWidthClass.of(width: wide))");
                w.indented(|w| {
                    w.line(".frame(maxWidth: .infinity, alignment: .topLeading)");
                    w.line(".background(");
                    w.indented(|w| {
                        w.block("GeometryReader { proxy in", "}", |w| {
                            w.line("Color.clear");
                            w.indented(|w| {
                                w.line(
                                    ".preference(key: WeftWidthKey.self, value: proxy.size.width)",
                                );
                            });
                        });
                    });
                    w.line(")");
                    w.block(
                        ".onPreferenceChange(WeftWidthKey.self) { said in",
                        "}",
                        |w| {
                            w.line("Task { @MainActor in wide = said }");
                        },
                    );
                });
            });
        },
    );
}

/// The reader for the window's width, which a component asks for by name.
///
/// The parent's width is the default and the right default; a component that says `by-window`
/// has said it wants the whole window, which is a different measurement and a different reader.
fn window_width_reader(w: &mut Writer) {
    w.comment(
        "/// ",
        "Reads the width of the window the view is in, and hands its class to the content. A \
         component asks for this instead of the parent's width when it adapts to the device \
         rather than to the space it was given.",
    );
    w.block(
        "public struct WeftWindowWidthReader<Content: View>: View {",
        "}",
        |w| {
            w.line("private let content: (WeftWidthClass) -> Content");
            w.line("@State private var width: CGFloat = WeftWindowWidthReader.windowWidth");
            w.blank();
            w.block(
                "public init(@ViewBuilder content: @escaping (WeftWidthClass) -> Content) {",
                "}",
                |w| w.line("self.content = content"),
            );
            w.blank();
            w.block("public var body: some View {", "}", |w| {
                w.line("content(WeftWidthClass.of(width: width))");
                w.indented(|w| {
                    w.line(".onReceive(Self.changes) { _ in");
                    w.indented(|w| w.line("width = WeftWindowWidthReader.windowWidth"));
                    w.line("}");
                });
            });
            w.blank();
            // A rotation changes the window and nothing the view can see, so the class is
            // refreshed from the notification rather than measured from the view.
            w.comment(
                "/// ",
                "Fires whenever the window's width may have changed.",
            );
            w.block(
                "static var changes: AnyPublisher<Void, Never> {",
                "}",
                |w| {
                    w.line("#if canImport(UIKit)");
                    w.line(
                        "return NotificationCenter.default\n    .publisher(for: \
                     UIDevice.orientationDidChangeNotification)\n    .map { _ in () }\n    \
                     .eraseToAnyPublisher()",
                    );
                    w.line("#else");
                    w.line("return Empty<Void, Never>().eraseToAnyPublisher()");
                    w.line("#endif");
                },
            );
            w.blank();
            w.comment("/// ", "The width of the window this process is showing.");
            w.comment("/// ", "");
            w.comment(
                "/// ",
                "The window's own width, never the screen's. An iPad in Split View hands an app a \
                 fraction of the screen, and a component told the whole of it would draw a desk \
                 arrangement in half a window — which is the one place a width class has to be \
                 right. The same window the safe-area insets are read from, for the same reason.",
            );
            w.block("static var windowWidth: CGFloat {", "}", |w| {
                w.line("#if canImport(UIKit)");
                w.line("return weftKeyWindow?.bounds.width ?? 0");
                w.line("#else");
                w.line("return 0");
                w.line("#endif");
            });
        },
    );
}

/// The small views the primitives lean on, and the colour and type helpers.
fn views(context: &SupportContext<'_>, target: &Target) -> String {
    let mut w = Writer::spaces();
    w.line(head(context, target));
    w.line("import SwiftUI");
    // The type metrics that scale a size the way the body style scales are UIKit's; a Mac
    // preview without it keeps the size as written.
    w.line("#if canImport(UIKit)");
    w.line("import UIKit");
    w.line("#endif");
    w.blank();
    color_extension(&mut w);
    w.blank();
    text_style(&mut w);
    typed(&mut w);
    w.blank();
    w.blank();
    image_view(&mut w);
    w.blank();
    progress_view(&mut w);
    w.blank();
    flow_layout(&mut w);
    w.finish()
}

/// A row whose children wrap at its edge. Compose has one and a browser wraps by itself; this
/// platform has no such stack, so Weft writes the layout.
fn flow_layout(w: &mut Writer) {
    w.comment(
        "/// ",
        "A row whose children wrap at its edge, like words in a paragraph: a child too wide for \
         what is left of the line takes the next line whole.",
    );
    w.block("struct WeftFlow: Layout {", "}", |w| {
        w.line("var spacing: CGFloat = 0");
        w.blank();
        w.comment(
            "/// ",
            "One pass over the children at a width, held so the measure and the place agree.",
        );
        w.block("struct Cache {", "}", |w| {
            w.line("var width: CGFloat = .nan");
            w.line("var points: [CGPoint] = []");
            w.line("var sizes: [CGSize] = []");
            w.line("var size: CGSize = .zero");
        });
        w.blank();
        w.line("func makeCache(subviews _: Subviews) -> Cache { Cache() }");
        w.blank();
        w.line(
            "func updateCache(_ cache: inout Cache, subviews _: Subviews) { cache.width = .nan }",
        );
        w.blank();
        w.block(
            "func sizeThatFits(proposal: ProposedViewSize, subviews: Subviews, cache: inout \
             Cache) -> CGSize {",
            "}",
            |w| {
                w.line("arrange(subviews, width: proposal.width ?? .infinity, cache: &cache)");
                w.line("return cache.size");
            },
        );
        w.blank();
        w.block(
            "func placeSubviews(in bounds: CGRect, proposal _: ProposedViewSize, subviews: \
             Subviews, cache: inout Cache) {",
            "}",
            |w| {
                w.line("arrange(subviews, width: bounds.width, cache: &cache)");
                w.block(
                    "for (index, point) in cache.points.enumerated() {",
                    "}",
                    |w| {
                        w.line("subviews[index].place(");
                        w.indented(|w| {
                            w.line(
                                "at: CGPoint(x: bounds.minX + point.x, y: bounds.minY + point.y),",
                            );
                            w.line("proposal: ProposedViewSize(cache.sizes[index])");
                        });
                        w.line(")");
                    },
                );
            },
        );
        w.blank();
        flow_arrange(w);
    });
}

/// The one pass a wrapping row makes over its children.
fn flow_arrange(w: &mut Writer) {
    w.comment(
        "/// ",
        "Where each child ends up, at a given width. One pass over the children, and a line \
         carries a handful.",
    );
    w.block(
        "private func arrange(_ subviews: Subviews, width: CGFloat, cache: inout Cache) {",
        "}",
        |w| {
            w.line(
                "guard cache.width != width || cache.points.count != subviews.count else { return }",
            );
            w.line("cache.width = width");
            w.line("cache.points = []");
            w.line("cache.sizes = []");
            w.line("var x: CGFloat = 0");
            w.line("var y: CGFloat = 0");
            w.line("var lineHeight: CGFloat = 0");
            w.line("var widest: CGFloat = 0");
            w.block("for subview in subviews {", "}", |w| {
                w.comment(
                    "// ",
                    "What the child would take on a line of its own decides where it goes. The \
                     measure is taken at an unbounded width and the place at the width that \
                     measure answered, so a child that fitted by a fraction of a point must fit \
                     it still: wrapping on that fraction put a short line on a second line \
                     nothing had height for.",
                );
                w.line("let room = max(0, width - x)");
                w.line("let ideal = subview.sizeThatFits(.unspecified).width");
                w.block("if ideal > room + 0.5, x > 0 {", "}", |w| {
                    w.line("x = 0");
                    w.line("y += lineHeight + spacing");
                    w.line("lineHeight = 0");
                });
                w.line(
                    "let size = subview.sizeThatFits(ProposedViewSize(width: max(0, width - x), \
                     height: nil))",
                );
                w.line("cache.points.append(CGPoint(x: x, y: y))");
                w.line("cache.sizes.append(size)");
                w.line("x += size.width + spacing");
                w.line("lineHeight = max(lineHeight, size.height)");
                w.line("widest = max(widest, x - spacing)");
            });
            w.comment(
                "// ",
                "What the children take, never the room they were offered: the narrower of the \
                 two answered nought to the nought-width probe a hugging parent makes, so a \
                 bubble around a short line collapsed and drew empty.",
            );
            w.line("cache.size = CGSize(width: widest, height: y + lineHeight)");
        },
    );
}

/// The waiting mark, the same on every target.
fn progress_view(w: &mut Writer) {
    w.comment(
        "/// ",
        "A mark that something is being waited on, the same on every target: three quarters of a \
         ring, two points wide with round ends, going round once every 800 milliseconds in the \
         foreground it is given. It keeps turning under Reduce Motion, because a wait that stood \
         still would read as a stall.",
    );
    w.block("struct WeftProgress: View {", "}", |w| {
        w.line("@State private var turned = false");
        w.blank();
        w.block("var body: some View {", "}", |w| {
            w.line("Circle()");
            w.indented(|w| {
                w.line(".trim(from: 0, to: 0.75)");
                w.line(".stroke(style: StrokeStyle(lineWidth: 2, lineCap: .round))");
                w.line(".padding(1)");
                w.line(".rotationEffect(.degrees(turned ? 360 : 0))");
                w.block(".onAppear {", "}", |w| {
                    w.block(
                        "withAnimation(.linear(duration: 0.8).repeatForever(autoreverses: false)) {",
                        "}",
                        |w| w.line("turned = true"),
                    );
                });
            });
        });
    });
}

/// A colour with a value for each appearance.
fn color_extension(w: &mut Writer) {
    w.comment(
        "/// ",
        "A colour with a value for each appearance, resolved by the system rather than by a \
         check in the view, so it follows a change of appearance while the app is running.",
    );
    w.block("public extension Color {", "}", |w| {
        w.block("init(light: Color, dark: Color) {", "}", |w| {
            w.line("#if canImport(UIKit)");
            w.block("self.init(UIColor { traits in", "})", |w| {
                w.line("traits.userInterfaceStyle == .dark ? UIColor(dark) : UIColor(light)");
            });
            w.line("#else");
            w.line("self = light");
            w.line("#endif");
        });
        w.blank();
        w.comment(
            "/// ",
            "The same, with the forms a reader who asked for more contrast is shown: the \
             system reads that setting with the appearance, so both follow a change while the \
             app is running.",
        );
        w.block(
            "init(light: Color, dark: Color, lightContrast: Color, darkContrast: Color) {",
            "}",
            |w| {
                w.line("#if canImport(UIKit)");
                w.block("self.init(UIColor { traits in", "})", |w| {
                    w.line("let more = traits.accessibilityContrast == .high");
                    w.line("if traits.userInterfaceStyle == .dark {");
                    w.indented(|w| w.line("return UIColor(more ? darkContrast : dark)"));
                    w.line("}");
                    w.line("return UIColor(more ? lightContrast : light)");
                });
                w.line("#else");
                w.line("self = light");
                w.line("#endif");
            },
        );
    });
}

/// The text style a token becomes, and the modifier that applies it.
/// The modifier a text style rides on, read again whenever the reader's type setting changes.
fn typed(w: &mut Writer) {
    w.comment(
        "/// ",
        "A text style laid on a view, read again whenever the reader's type setting changes.",
    );
    w.block("private struct WeftTyped: ViewModifier {", "}", |w| {
        w.line("let style: WeftTextStyle");
        w.line("@Environment(\\.dynamicTypeSize) private var typeSize");
        // A reader who asked for bold text asked for every word, and a weight written by name
        // ignores the setting the way a size written in points ignored Dynamic Type.
        w.line("@Environment(\\.legibilityWeight) private var legibility");
        w.blank();
        w.block("func body(content: Content) -> some View {", "}", |w| {
            w.line("let size = style.scaledSize");
            w.line("let scale = style.size > 0 ? size / style.size : 1");
            // The line height the design wrote, against the one the face itself keeps: a line
            // set at one and a third of its size is taller than the face's own, and this
            // platform gives a single line the face's height and nothing else. Every other
            // target gives the first line the design's height too, so a row of one line came
            // out shorter here than the same row everywhere else. The difference is shared
            // above and below, which is where a line box puts it.
            w.line("let asked = (style.lineHeight ?? style.size) * scale");
            w.line("let natural = style.naturalLineHeight(at: size)");
            w.line("let over = max(0, asked - natural)");
            w.line("content");
            w.indented(|w| {
                w.line(".font(style.font(at: size, bolder: legibility == .bold))");
                w.line(".tracking((style.tracking ?? 0) * scale)");
                w.line(".lineSpacing(over)");
                w.line(".padding(.vertical, over / 2)");
            });
        });
    });
    w.blank();
}

/// The font a style makes at a size, and the size the reader's setting scales it to.
fn fonts(w: &mut Writer) {
    w.comment(
        "/// ",
        "The font this style asks for at a size, which is its own size scaled to the reader's \
         type setting: a font asked for by points alone never follows Dynamic Type, so the \
         points are scaled the way the body style is before the font is made.",
    );
    w.block(
        "public func font(at size: CGFloat, bolder: Bool = false) -> Font {",
        "}",
        |w| {
            w.line("let asked = bolder ? WeftTextStyle.bolder(weight) : weight");
            w.line("if let family {");
            w.indented(|w| w.line("return .custom(family, size: size).weight(asked)"));
            w.line("}");
            w.line("return .system(size: size, weight: asked)");
        },
    );
    w.blank();
    w.comment(
        "/// ",
        "One step heavier, for a reader who asked for bold text: every weight moves up the scale \
         rather than to black, so the difference a design draws between a name and the line under \
         it survives the setting.",
    );
    w.block(
        "static func bolder(_ weight: Font.Weight) -> Font.Weight {",
        "}",
        |w| {
            w.block("switch weight {", "}", |w| {
                w.line("case .ultraLight: return .light");
                w.line("case .thin: return .regular");
                w.line("case .light: return .medium");
                w.line("case .regular: return .semibold");
                w.line("case .medium: return .semibold");
                w.line("case .semibold: return .bold");
                w.line("case .bold: return .heavy");
                w.line("default: return .black");
            });
        },
    );
    w.blank();
    w.comment(
        "/// ",
        "What the face itself keeps between baselines at this size, which the design's own line \
         height is measured against. A family the app has not loaded falls back to the system \
         face, and this asks for what is actually drawn rather than what was asked for.",
    );
    w.block(
        "public func naturalLineHeight(at size: CGFloat) -> CGFloat {",
        "}",
        |w| {
            w.line("#if canImport(UIKit)");
            w.line("let face = family.flatMap { UIFont(name: $0, size: size) }");
            w.line("return (face ?? UIFont.systemFont(ofSize: size)).lineHeight");
            w.line("#elseif canImport(AppKit)");
            w.line("let face = family.flatMap { NSFont(name: $0, size: size) }");
            w.line("let drawn = face ?? NSFont.systemFont(ofSize: size)");
            // How far a line takes, which is between baselines: the box a face could draw in is
            // larger than that, and measuring by the box said every line was already taller than
            // the design asked for, so nothing was added and a row came out short.
            w.line("return drawn.ascender - drawn.descender + drawn.leading");
            w.line("#else");
            w.line("return size * 1.2");
            w.line("#endif");
        },
    );
    w.blank();
    w.comment(
        "/// ",
        "The style's size as the reader's type setting scales it, body for body.",
    );
    w.block("public var scaledSize: CGFloat {", "}", |w| {
        w.line("#if canImport(UIKit)");
        w.line("return UIFontMetrics(forTextStyle: .body).scaledValue(for: size)");
        w.line("#else");
        w.line("return size");
        w.line("#endif");
    });
}

fn text_style(w: &mut Writer) {
    w.comment("/// ", "A text style from the design tokens.");
    w.block("public struct WeftTextStyle: Sendable {", "}", |w| {
        w.line("public let family: String?");
        w.line("public let size: CGFloat");
        w.line("public let weight: Font.Weight");
        w.line("public let lineHeight: CGFloat?");
        w.line("public let tracking: CGFloat?");
        w.blank();
        crate::wrap::block(
            w,
            "public init(family: String? = nil, size: CGFloat, weight: Font.Weight, \
             lineHeight: CGFloat? = nil, tracking: CGFloat? = nil) {",
            "}",
            |w| {
                for field in ["family", "size", "weight", "lineHeight", "tracking"] {
                    w.line(format!("self.{field} = {field}"));
                }
            },
        );
        w.blank();
        w.comment(
            "/// ",
            "The same style at another size. The family, the weight, the line height and the \
             letter spacing all stay this style's: only the size is the caller's, for letters \
             that have to be a share of something the caller sized.",
        );
        crate::wrap::block(
            w,
            "public func at(_ size: CGFloat) -> WeftTextStyle {",
            "}",
            |w| {
                w.line(
                    "WeftTextStyle(family: family, size: size, weight: weight, \
                     lineHeight: lineHeight, tracking: tracking)",
                );
            },
        );
        w.blank();
        fonts(w);
    });
    w.block("public extension View {", "}", |w| {
        w.comment("/// ", "Apply a text style from the design tokens.");
        w.block(
            "func weftType(_ style: WeftTextStyle) -> some View {",
            "}",
            |w| w.line("modifier(WeftTyped(style: style))"),
        );
        w.blank();
        w.comment(
            "/// ",
            "Take this fraction of the width the parent allows. Compose and the browser each \
             say a fraction of the parent in one word; this platform has none, and \
             `containerRelativeFrame` reads the nearest scroll view or window rather than the \
             stack the view sits in — so nested, it sized a bar against the whole screen. The \
             parent's own length is read behind the view, where reading it changes no layout.",
        );
        w.block(
            "func weftWidthShare(_ share: Double) -> some View {",
            "}",
            |w| w.line("modifier(WeftShare(share: share, axis: .horizontal))"),
        );
        w.blank();
        w.comment(
            "/// ",
            "The same fraction, of the height the parent allows.",
        );
        w.block(
            "func weftHeightShare(_ share: Double) -> some View {",
            "}",
            |w| w.line("modifier(WeftShare(share: share, axis: .vertical))"),
        );
    });
    w.blank();
    share_layouts(w);
    w.blank();
    finger(w);
    w.blank();
    press(w);
    w.blank();
    turning_modifier(w);
    w.blank();
    share_modifier(w);
}

/// The turn behind a looping animation, read every frame rather than animated end to end.
fn turning_modifier(w: &mut Writer) {
    w.comment(
        "/// ",
        "A value that goes round and round, read from the clock rather than animated from one \
         end to the other. This platform interpolates what a modifier works out, not the turn \
         behind it, so a beat written as thirds — up, then down, then wait — was sampled at \
         nought and at one and nowhere in between; both ends being the same, three dots meant to \
         run sat perfectly still.",
    );
    w.block("struct WeftTurning: ViewModifier {", "}", |w| {
        w.comment("/// ", "How long one turn takes.");
        w.line("let period: WeftSeconds");
        w.comment("/// ", "How long it waits before its first turn.");
        w.line("let after: WeftSeconds");
        w.comment(
            "/// ",
            "Whether it comes back the way it went rather than starting over.",
        );
        w.line("let back: Bool");
        w.line("@Binding var turn: Double");
        w.line("@State private var began = Date()");
        w.blank();
        w.block("func body(content: Content) -> some View {", "}", |w| {
            w.block("if weftStillPreferred {", "} else {", |w| w.line("content"));
            w.indented(|w| {
                w.block("TimelineView(.animation) { now in", "}", |w| {
                    w.block("content.onChange(of: now.date) { _, at in", "}", |w| {
                        w.line("turn = turned(at: at)");
                    });
                });
            });
            w.line("}");
        });
        w.blank();
        w.comment(
            "/// ",
            "Where the turn stands at a moment: nothing until the wait is out, then round once \
             every period, and back the way it came where it goes back.",
        );
        w.block("private func turned(at: Date) -> Double {", "}", |w| {
            w.line("let run = at.timeIntervalSince(began) - after");
            w.line("guard run > 0, period > 0 else { return 0 }");
            w.line("let round = (run / period).truncatingRemainder(dividingBy: 1)");
            w.line("return back ? (round < 0.5 ? round * 2 : 2 - round * 2) : round");
        });
    });
}

/// The one pressed look, written once: the label dims while the finger is down, eased.
fn press(w: &mut Writer) {
    w.comment(
        "/// ",
        "What a control looks like while it is pressed, the same on every target: the label dims \
         to six tenths and eases back, over a short ease-in-out. The platform's own plain style \
         dimmed by its own amount here and nothing dimmed on Compose, which was two looks. A \
         control that cannot be acted on sits at four tenths.",
    );
    w.block("struct WeftPress: ButtonStyle {", "}", |w| {
        w.line("@Environment(\\.isEnabled) private var isEnabled");
        w.blank();
        w.block(
            "func makeBody(configuration: Configuration) -> some View {",
            "}",
            |w| {
                w.line("configuration.label");
                w.indented(|w| {
                    w.line(".opacity(!isEnabled ? 0.4 : configuration.isPressed ? 0.6 : 1)");
                    w.line(
                        ".animation(.easeInOut(duration: 0.12), value: configuration.isPressed)",
                    );
                });
            },
        );
    });
}

/// What a control answers on, written once.
fn finger(w: &mut Writer) {
    w.block("extension View {", "}", |w| {
        w.comment(
            "/// ",
            "What a control answers on: the whole of its own box. This platform hit-tests what a \
             view drew, so a row of a face and some words answered on the glyphs and nowhere \
             between them — the other two answer over their bounds already, and this is what \
             makes the three the same. The box is the design's to size; a minimum written here \
             grew the drawing, and a name plate carrying a fifteen-point follow came out fifty \
             tall and covered the face behind it.",
        );
        w.block("func weftTarget() -> some View {", "}", |w| {
            w.line("contentShape(Rectangle())");
        });
    });
}

/// The share behind `weftWidthShare`: a layout value the weighted stacks read, eased to its
/// new value so a bar moves with the numbers rather than jumping.
fn share_modifier(w: &mut Writer) {
    w.comment(
        "/// ",
        "A share of the stack this sits in, read by `WeftShareRow` and `WeftShareColumn` as a \
         weight: the room left after the children with no share is split among the rest in \
         proportion, as Compose weighs a row and the browser grows a flex. The share eases to \
         each new value, so the layout moves rather than jumps.",
    );
    w.block("private struct WeftShare: ViewModifier {", "}", |w| {
        w.line("let share: Double");
        w.line("let axis: Axis");
        w.line("@State private var eased: Double = 0");
        w.blank();
        w.block("func body(content: Content) -> some View {", "}", |w| {
            w.line("content");
            w.indented(|w| {
                w.line(".layoutValue(key: WeftShareKey.self, value: eased)");
                w.line(".onAppear { eased = share }");
                w.line(".onChange(of: share) { _, now in withAnimation(.easeOut(duration: 0.5)) { eased = now } }");
            });
        });
    });
}

/// The two weighted stacks, written once: a row and a column that split the room left by the
/// children with no share among the ones with one, in proportion.
fn share_layouts(w: &mut Writer) {
    w.comment(
        "/// ",
        "How much of the stack a child takes along its axis, nothing for a child sized by what \
         it holds.",
    );
    w.block("struct WeftShareKey: LayoutValueKey {", "}", |w| {
        w.line("static let defaultValue: Double = 0");
    });
    w.blank();
    w.comment(
        "/// ",
        "A row whose children may take shares of it: the ones with none are given what they ask \
         for, and the rest of the width is split among the shares in proportion, each held to \
         its own box. The same as a weighted row on Compose and a flex row in the browser. It \
         is as tall as its tallest child: a row offered a whole sheet is not the sheet.",
    );
    w.block("struct WeftShareRow: Layout {", "}", |w| {
        w.line("var alignment: VerticalAlignment = .center");
        w.line("var spacing: CGFloat = 0");
        w.blank();
        w.block(
            "init(alignment: VerticalAlignment = .center, spacing: CGFloat? = nil) {",
            "}",
            |w| {
                w.line("self.alignment = alignment");
                w.line("self.spacing = spacing ?? 0");
            },
        );
        w.blank();
        w.block(
            "func sizeThatFits(proposal: ProposedViewSize, subviews: Subviews, cache: inout ()) -> CGSize {",
            "}",
            |w| {
                w.line("let width = proposal.width ?? subviews.reduce(0) { $0 + $1.sizeThatFits(.unspecified).width } + spacing * CGFloat(max(0, subviews.count - 1))");
                w.line("let height = subviews.map { $0.sizeThatFits(ProposedViewSize(width: width, height: proposal.height)).height }.max() ?? 0");
                w.line("return CGSize(width: width, height: height)");
            },
        );
        w.blank();
        w.block(
            "func placeSubviews(in bounds: CGRect, proposal: ProposedViewSize, subviews: Subviews, cache: inout ()) {",
            "}",
            |w| {
                w.line("let shares = subviews.map { $0[WeftShareKey.self] }");
                w.line("let total = shares.reduce(0, +)");
                w.line("let fixed = zip(subviews, shares).reduce(CGFloat(0)) { $1.1 > 0 ? $0 : $0 + $1.0.sizeThatFits(.unspecified).width }");
                w.line("let room = max(0, bounds.width - fixed - spacing * CGFloat(max(0, subviews.count - 1)))");
                w.line("var x = bounds.minX");
                w.block("for (view, share) in zip(subviews, shares) {", "}", |w| {
                    w.line("let width = share > 0 && total > 0 ? room * CGFloat(share / total) : view.sizeThatFits(.unspecified).width");
                    w.line("let size = view.sizeThatFits(ProposedViewSize(width: width, height: bounds.height))");
                    w.line("let y = alignment == .top ? bounds.minY : (alignment == .bottom ? bounds.maxY - size.height : bounds.midY - size.height / 2)");
                    w.line("view.place(at: CGPoint(x: x, y: y), proposal: ProposedViewSize(width: width, height: bounds.height))");
                    w.line("x += width + spacing");
                });
            },
        );
    });
    w.blank();
    share_column(w);
}

/// The weighted column, the row's twin down the other axis.
fn share_column(w: &mut Writer) {
    w.comment(
        "/// ",
        "The same down a column: the children with no share take their own height, and the rest \
         of the height is split among the shares in proportion.",
    );
    w.block("struct WeftShareColumn: Layout {", "}", |w| {
        w.line("var alignment: HorizontalAlignment = .center");
        w.line("var spacing: CGFloat = 0");
        w.blank();
        w.block(
            "init(alignment: HorizontalAlignment = .center, spacing: CGFloat? = nil) {",
            "}",
            |w| {
                w.line("self.alignment = alignment");
                w.line("self.spacing = spacing ?? 0");
            },
        );
        w.blank();
        w.block(
            "func sizeThatFits(proposal: ProposedViewSize, subviews: Subviews, cache: inout ()) -> CGSize {",
            "}",
            |w| {
                w.line("let height = proposal.height ?? subviews.reduce(0) { $0 + $1.sizeThatFits(.unspecified).height } + spacing * CGFloat(max(0, subviews.count - 1))");
                w.line("let width = subviews.map { $0.sizeThatFits(ProposedViewSize(width: proposal.width, height: height)).width }.max() ?? 0");
                w.line("return CGSize(width: width, height: height)");
            },
        );
        w.blank();
        w.block(
            "func placeSubviews(in bounds: CGRect, proposal: ProposedViewSize, subviews: Subviews, cache: inout ()) {",
            "}",
            |w| {
                w.line("let shares = subviews.map { $0[WeftShareKey.self] }");
                w.line("let total = shares.reduce(0, +)");
                w.line("let fixed = zip(subviews, shares).reduce(CGFloat(0)) { $1.1 > 0 ? $0 : $0 + $1.0.sizeThatFits(.unspecified).height }");
                w.line("let room = max(0, bounds.height - fixed - spacing * CGFloat(max(0, subviews.count - 1)))");
                w.line("var y = bounds.minY");
                w.block("for (view, share) in zip(subviews, shares) {", "}", |w| {
                    w.line("let height = share > 0 && total > 0 ? room * CGFloat(share / total) : view.sizeThatFits(.unspecified).height");
                    w.line("let size = view.sizeThatFits(ProposedViewSize(width: bounds.width, height: height))");
                    w.line("let x = alignment == .leading ? bounds.minX : (alignment == .trailing ? bounds.maxX - size.width : bounds.midX - size.width / 2)");
                    w.line("view.place(at: CGPoint(x: x, y: y), proposal: ProposedViewSize(width: bounds.width, height: height))");
                    w.line("y += height + spacing");
                });
            },
        );
    });
}

/// The one view behind the `Image` primitive, covering a URL and the asset catalogue.
fn image_view(w: &mut Writer) {
    w.comment(
        "/// ",
        "A picture from a URL or from the asset catalogue, so one primitive covers both. A URL \
         needs a loader the app chooses, which is what `weftImageLoader` is for.",
    );
    w.block("public struct WeftImage: View {", "}", |w| {
        w.line("public enum Fit: Sendable { case fill, fit }");
        w.blank();
        w.line("private let url: URL?");
        w.line("private let name: String?");
        w.line("private let fit: Fit");
        w.blank();
        w.block(
            "public init(url: String? = nil, name: String? = nil, fit: Fit = .fill) {",
            "}",
            |w| {
                w.line("self.url = url.flatMap(URL.init(string:))");
                w.line("self.name = name");
                w.line("self.fit = fit");
            },
        );
        w.blank();
        w.block("public var body: some View {", "}", |w| {
            w.line("if let url {");
            w.indented(|w| {
                // How a picture is loaded is the app's: its cache, its decode size, its
                // placeholder. `weftImageLoader` is where the app says so.
                w.line("weftImageLoader(url, mode)");
            });
            w.line("} else if let name {");
            w.indented(|w| w.line("Image(name).resizable().aspectRatio(contentMode: mode)"));
            w.line("} else {");
            w.indented(|w| w.line("Color.clear"));
            w.line("}");
        });
        w.blank();
        w.block("private var mode: ContentMode {", "}", |w| {
            w.line("fit == .fill ? .fill : .fit");
        });
    });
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

/// The weight `SwiftUI` calls this one. Its scale is named differently from the web's: there is no
/// extra-light or extra-bold, and what the rest of the world calls 800 is `heavy` here.
fn swift_weight(weight: tokens::FontWeight) -> &'static str {
    match weight.0 {
        0..=149 => "thin",
        150..=249 => "ultraLight",
        250..=349 => "light",
        350..=449 => "regular",
        450..=549 => "medium",
        550..=649 => "semibold",
        650..=749 => "bold",
        750..=849 => "heavy",
        _ => "black",
    }
}

/// A colour as a `SwiftUI` literal.
fn swift_color(color: Color) -> String {
    let [red, green, blue, alpha] = color.components();
    format!(
        "Color(.sRGB, red: {}, green: {}, blue: {}, opacity: {})",
        round(red),
        round(green),
        round(blue),
        round(alpha)
    )
}

/// Four decimal places is exact enough for an eight-bit channel and reads cleanly.
fn round(value: f64) -> String {
    let rounded = (value * 10_000.0).round() / 10_000.0;
    number(rounded)
}

/// The protocol the application implements for everything its components ask it to do.
///
/// A capability is a call, not a view: take a photo, take a payment, make the phone tap back. The
/// signature is written here and the body is the application's, so the call site is checked by the
/// Swift compiler like any other — no bridge, no string-keyed lookup, and no JSON for a call that
/// never leaves the device.
pub fn capabilities(context: &SupportContext<'_>, target: &Target) -> String {
    let mut w = Writer::spaces();
    w.line(head(context, target));
    w.line("import SwiftUI");
    w.blank();

    // An application that names a module for its models imports them from somewhere, which makes
    // them public and this protocol public with them. One that names none is a single module,
    // where every model is already in scope and internal — and a public signature naming an
    // internal type is not a thing Swift will compile.
    let imported = context
        .config
        .models
        .module(&Target::known(Target::IOS))
        .is_some_and(|module| !module.trim().is_empty());
    let open = if imported { "public " } else { "" };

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
            "/// ",
            &format!("What {name} can answer with when it cannot."),
        );
        w.block(
            format!("{open}enum {name}Problem: Error, Sendable {{"),
            "}",
            |w| {
                for case in &capability.fails {
                    w.line(format!("case {}", emit::lower_camel(case)));
                }
            },
        );
        w.blank();
    }

    w.comment(
        "/// ",
        "Everything this project's components ask the application to do. One type, implemented \
         once, handed to whatever needs it.",
    );
    w.block(
        format!("{open}protocol WeftCapabilities: Sendable {{"),
        "}",
        |w| {
            for (at, name) in context.capabilities.names().enumerate() {
                let Some(capability) = context.capabilities.get(name) else {
                    continue;
                };
                if at > 0 {
                    w.blank();
                }
                w.comment("/// ", &capability.doc);
                w.line(signature(name, capability));
            }
        },
    );
    w.finish()
}

/// One capability as the Swift a protocol declares.
fn signature(name: &str, capability: &pass::Capability) -> String {
    let parameters: Vec<String> = capability
        .takes
        .iter()
        .map(|parameter| {
            format!(
                "{}: {}",
                parameter.name,
                swift_of(&parameter.takes).unwrap_or_else(|| "String".to_owned())
            )
        })
        .collect();
    let gives = capability
        .gives
        .as_deref()
        .and_then(swift_of)
        .map_or(String::new(), |ty| format!(" -> {ty}"));
    // Anything that can be given up on is asynchronous by construction: Swift cancels a task, and
    // a call that cannot be cancelled has no business suspending.
    let shape = match (capability.cancellable, capability.fails.is_empty()) {
        (true, true) => " async",
        (true, false) => " async throws",
        (false, true) => "",
        (false, false) => " throws",
    };
    format!(
        "func {}({}){shape}{gives}",
        emit::lower_camel(name),
        parameters.join(", ")
    )
}

/// A declared type as Swift, or nothing where there is nothing to write.
fn swift_of(written: &str) -> Option<String> {
    pass::read_type(written).map(|ty| crate::swift_type(&ty))
}
