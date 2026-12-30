//! The `SwiftUI` emitter.
//!
//! Ordinary Swift views in a Swift package, generated against the iOS minimum the project
//! declares. Nothing from Weft is imported at run time, and nothing from Weft ships inside the
//! app: the output is source the team's own build compiles.

mod expr;
mod support;
mod view;
mod wrap;

use emit::{Writer, header, lower_camel, upper_camel};
use ir::{Component, Node, Prop, Target, Type};
use plugin::{Context, Emitter, Generated, PackageContext, SupportContext, Toolchain};

/// Writes `SwiftUI` for a component.
pub struct SwiftUi;

impl Emitter for SwiftUi {
    /// A Swift package, which is what a `SwiftUI` consumer adds by URL and imports by name.
    fn packaged(
        &self,
        context: &PackageContext<'_>,
    ) -> Result<Vec<Generated>, Vec<diag::Diagnostic>> {
        let name = emit::upper_camel(context.name);
        let ios = context.config.targets.version("ios_min", "17").major();
        let lines = [
            "// swift-tools-version: 6.0".to_owned(),
            format!(
                "// Written by Weft {}. A package of generated views, usable with no Weft \
                 installed.",
                context.weft_version
            ),
            "import PackageDescription".to_owned(),
            String::new(),
            "let package = Package(".to_owned(),
            format!("    name: \"{name}\","),
            // A package built on a Mac compiles for macOS whether or not anybody asked, and one
            // with no macOS floor is compiled against a release from before `SwiftUI` existed.
            // The floor is 14 because that is where a preview can state the size it renders at.
            format!("    platforms: [.iOS(.v{ios}), .macOS(.v14)],"),
            format!("    products: [.library(name: \"{name}\", targets: [\"{name}\"])],"),
            format!(
                "    targets: [.target(name: \"{name}\", path: \"{}\")]",
                context.sources
            ),
            ")".to_owned(),
        ];
        Ok(vec![Generated::new(
            "Package.swift",
            format!("{}\n", lines.join("\n")),
        )])
    }

    fn output_under(&self) -> &'static str {
        "Generated/Weft"
    }

    /// Swift 6.4 ships with Xcode 27; 6.3 is the previous major teams are still on.
    fn toolchains(&self) -> &[Toolchain] {
        &[
            Toolchain {
                key: "swift",
                oldest: "6.3",
                newest: "6.4",
                found_in: "the Xcode project",

                default_to: "",
            },
            Toolchain {
                key: "ios_min",
                oldest: "16",
                newest: "27",
                found_in: "the deployment target",

                default_to: "17",
            },
        ]
    }

    fn target(&self) -> Target {
        Target::known(Target::IOS)
    }

    fn extension(&self) -> &'static str {
        "swift"
    }

    fn min_touch_target(&self) -> f32 {
        44.0
    }

    fn describe(&self) -> String {
        "SwiftUI views in a Swift package".to_owned()
    }

    fn emit(&self, context: &Context<'_>) -> Result<Vec<Generated>, Vec<diag::Diagnostic>> {
        let component = context.component;
        let mut w = Writer::spaces();
        w.line(
            header(
                "//",
                &component.source,
                context.weft_version,
                &self.target(),
            )
            .trim_end(),
        );
        w.blank();
        w.line("import SwiftUI");
        if component.translates()
            && let Some(module) = context
                .config
                .translations
                .module(&Target::known(Target::IOS))
        {
            w.line(format!("import {module}"));
        }
        for module in imported_modules(component, context) {
            w.line(format!("import {module}"));
        }
        w.blank();

        if let Some(doc) = &component.doc {
            w.comment("/// ", doc);
        }
        // A component that draws a caller's children is generic over whatever they pass, which is
        // how every container in `SwiftUI` is written.
        // Each slot is generic over whatever the caller puts in it, so one slot holding a label and
        // another holding a button stay two different types. A component can take both a nameless
        // slot and named ones — a pile names its mark and fills a slot per face — so both are
        // declared rather than one standing for the other.
        let mut parameters: Vec<String> = Vec::new();
        if component.takes_content() {
            parameters.push("Content: View".to_owned());
        }
        parameters.extend(
            component
                .slot_names()
                .iter()
                .map(|name| format!("{}: View", generic_of(name))),
        );
        let head = if parameters.is_empty() {
            format!("struct {}: View {{", component.name)
        } else {
            format!(
                "struct {}<{}>: View {{",
                component.name,
                parameters.join(", ")
            )
        };
        w.block(head, "}", |w| {
            Self::signature(w, component);
            Self::state(w, component);
            w.blank();
            Self::body(w, context);
        });

        // A caller with nothing to put inside still calls it by name alone, so every generic is
        // given the empty view for them — the nameless slot and the named ones alike, because a
        // component with only named slots is just as uncallable without them.
        if component.takes_content() || !component.slot_names().is_empty() {
            w.blank();
            Self::empty_content_init(&mut w, component);
        }

        w.blank();
        Self::previews(
            &mut w,
            component,
            context.config.targets.version("ios_min", "17").major(),
            context.tokens,
        );

        Ok(vec![Generated::new(
            format!("{}.swift", component.name),
            w.finish(),
        )])
    }

    fn emit_support(
        &self,
        context: &SupportContext<'_>,
    ) -> Result<Vec<Generated>, Vec<diag::Diagnostic>> {
        Ok(support::files(context, &self.target()))
    }
}

impl SwiftUi {
    /// The stored properties a component takes: its props, then a closure per event.
    fn signature(w: &mut Writer, component: &Component) {
        for prop in &component.props {
            if let Some(doc) = &prop.doc {
                w.comment("/// ", doc);
            }
            // A prop Weft calls optional has to be omittable at the call site, which in Swift
            // means a `var` with a default: a `let` with one is left out of the memberwise
            // initialiser altogether.
            if let Some(default) = &prop.default {
                w.line(format!(
                    "var {}: {} = {}",
                    prop.name,
                    swift_type(&prop.ty),
                    expr::write(default)
                ));
            } else if prop.ty.is_optional() {
                // An optional property starts empty by itself; saying `= nil` says it twice.
                w.line(format!("var {}: {}", prop.name, swift_type(&prop.ty)));
            } else {
                w.line(format!("let {}: {}", prop.name, swift_type(&prop.ty)));
            }
        }
        for event in &component.events {
            // A payload the author named keeps its name, written the way Swift names a closure's
            // argument. One Weft never named is left as a bare type.
            let parameters: Vec<String> = event
                .params
                .iter()
                .enumerate()
                .map(|(i, param)| {
                    if param.name == format!("value{i}") {
                        swift_type(&param.ty)
                    } else {
                        format!("_ {}: {}", param.name, swift_type(&param.ty))
                    }
                })
                .collect();
            w.line(format!(
                "var {}: ({}) -> Void = {}",
                callback_name(&event.name),
                parameters.join(", "),
                ignoring(event.params.len())
            ));
        }
        // One property per named slot, each built the way every `SwiftUI` container takes its
        // children.
        for name in &component.slot_names() {
            w.line(format!(
                "@ViewBuilder var {name}: () -> {}",
                generic_of(name)
            ));
        }
        if component.takes_content() {
            // The children a caller passes, built the way every `SwiftUI` container takes them.
            // A slot drawn once per item is handed which item it is drawing.
            if component.content_takes_index() {
                w.line("@ViewBuilder var content: (Int) -> Content");
            } else {
                w.line("@ViewBuilder var content: Content");
            }
        }
    }

    /// The initialiser a caller uses when it passes no children at all.
    fn empty_content_init(w: &mut Writer, component: &Component) {
        let name = &component.name;
        let mut parameters: Vec<String> = Vec::new();
        let mut arguments: Vec<String> = Vec::new();
        for prop in &component.props {
            let ty = swift_type(&prop.ty);
            match (&prop.default, prop.ty.is_optional()) {
                (Some(default), _) => {
                    parameters.push(format!("{}: {ty} = {}", prop.name, expr::write(default)));
                }
                (None, true) => parameters.push(format!("{}: {ty} = nil", prop.name)),
                (None, false) => parameters.push(format!("{}: {ty}", prop.name)),
            }
            arguments.push(format!("{}: {}", prop.name, prop.name));
        }
        for event in &component.events {
            let types: Vec<String> = event
                .params
                .iter()
                .map(|param| swift_type(&param.ty))
                .collect();
            let name = callback_name(&event.name);
            parameters.push(format!(
                "{name}: @escaping ({}) -> Void = {}",
                types.join(", "),
                ignoring(event.params.len())
            ));
            arguments.push(format!("{name}: {name}"));
        }
        let slots = component.slot_names();
        // Every generic the component declares is pinned to the empty view, the nameless one and
        // the named ones alike: a component that takes both leaves neither unbound.
        let mut bounds: Vec<String> = Vec::new();
        if component.takes_content() {
            bounds.push("Content == EmptyView".to_owned());
        }
        bounds.extend(
            slots
                .iter()
                .map(|slot| format!("{} == EmptyView", generic_of(slot))),
        );
        let bound = bounds.join(", ");
        // A slot drawn once per item still takes the item, and draws nothing with it; a named
        // slot is filled by name, so every one of them is handed an empty view by name too.
        let tail = if !component.takes_content() {
            String::from(")")
        } else if component.content_takes_index() {
            String::from(") { _ in EmptyView() }")
        } else {
            String::from(") { EmptyView() }")
        };
        for slot in &slots {
            arguments.push(format!("{slot}: {{ EmptyView() }}"));
        }
        wrap::clause(
            w,
            &format!("extension {name}"),
            &format!("where {bound}"),
            "{",
            |w| {
                // A component with many props runs past what any of these apps lint at, so the
                // signature and the call it forwards take one parameter to a line.
                wrap::parameters(w, "init(", &parameters, ") {");
                w.indented(|w| {
                    wrap::parameters(w, "self.init(", &arguments, &tail);
                });
                w.line("}");
            },
        );
    }

    /// Local state and derived values.
    fn state(w: &mut Writer, component: &Component) {
        for state in &component.state {
            // A value that keeps turning starts where a turn starts; what moves it is written on
            // the body, because SwiftUI animates a change rather than a view.
            if let ir::Expr::Turn { .. } = state.initial {
                w.line(format!("@State private var {} = 0.0", state.name));
                continue;
            }
            // State that starts empty says nothing about what it will hold, so the type is
            // written beside it. State that starts from a value already says it.
            let held = if matches!(state.initial, ir::Expr::Nothing { .. }) {
                format!(": {}", swift_type(&state.ty))
            } else {
                String::new()
            };
            w.line(format!(
                "@State private var {}{held} = {}",
                state.name,
                expr::write(&state.initial)
            ));
        }
        for computed in &component.computed {
            w.blank();
            w.line(format!(
                "private var {}: {} {{",
                computed.name,
                computed_type(computed)
            ));
            w.indented(|w| w.line(expr::write(&computed.expr)));
            w.line("}");
        }
    }

    /// The view itself, wrapped in a width reader when anything in it adapts.
    fn body(w: &mut Writer, context: &Context<'_>) {
        let component = context.component;
        // A token that varies by width class makes the component responsive too, because
        // reading it needs the width.
        let responsive = component.reads_parent_width()
            || !emit::varying_tokens(context.tokens, component).is_empty();
        let view = view::View {
            adapters: context.adapters,
            tokens: context.tokens,
            siblings: context.siblings,
            optionals: &component.optional_names(),
            texts: &component.text_names(),
            in_control: false,
        };
        let window = component.reads_window_width();
        w.block("var body: some View {", "}", |w| {
            // iOS has two size classes, so the reader keeps the real width and splits regular by
            // it, which is what gives medium, large and extra large. A component that switches on
            // the window asks for a second reader, because that is a different measurement.
            let inner = |w: &mut Writer| {
                if window {
                    w.block("WeftWindowWidthReader { weftWindowWidth in", "}", |w| {
                        view.node(w, &component.body);
                    });
                } else {
                    view.node(w, &component.body);
                }
            };
            let turning = |w: &mut Writer| {
                if responsive {
                    w.block("WeftWidthReader { weftWidth in", "}", inner);
                } else {
                    inner(w);
                }
            };
            turning(w);
            // A value that keeps turning is set going once the view appears, and left where it
            // starts for somebody who asked for less movement.
            for state in &component.state {
                let ir::Expr::Turn {
                    duration,
                    turning,
                    after,
                    share,
                    on,
                    ..
                } = &state.initial
                else {
                    continue;
                };
                // A turn that goes round and round is read every frame rather than animated
                // from end to end: this platform interpolates the value a modifier works out,
                // not the turn behind it, so a beat written as thirds — up, down, wait — was
                // sampled at nought and at one and nowhere in between. Both ends being the
                // same, three dots meant to run sat perfectly still.
                if *turning != ir::Turning::Once {
                    let delay = match (after, share) {
                        (Some(after), _) => expr::write(after),
                        (None, Some(share)) => {
                            format!("{} * {}", expr::write(duration), expr::write(share))
                        }
                        (None, None) => "0".to_owned(),
                    };
                    w.line(format!(
                        ".modifier(WeftTurning(period: {}, after: {delay}, back: {}, turn: ${}))",
                        expr::write(duration),
                        *turning == ir::Turning::Back,
                        state.name
                    ));
                    continue;
                }
                // A beat that names something runs each time that becomes true, and at no other
                // moment: not while it stays true, and not on arrival with it already true. A
                // beat that names nothing runs as the component arrives.
                let opening = match on {
                    Some(on) => format!(".onChange(of: {}) {{ was, now in", expr::write(on)),
                    None => ".onAppear {".to_owned(),
                };
                w.block(opening, "}", |w| {
                    w.line("guard !weftStillPreferred else { return }");
                    if on.is_some() {
                        w.line("guard now, !was else { return }");
                        w.line(format!("{} = 0", state.name));
                    }
                    wrap::block(
                        w,
                        &format!(
                            "withAnimation({}{}) {{",
                            swift_turn(*turning, &expr::write(duration)),
                            // A share of the turn, worked out in this platform's own unit: a
                            // duration here is already seconds, so the share multiplies it.
                            match (after, share) {
                                (Some(after), _) => format!(".delay({})", expr::write(after)),
                                (None, Some(share)) => format!(
                                    ".delay({} * {})",
                                    expr::write(duration),
                                    expr::write(share)
                                ),
                                (None, None) => String::new(),
                            }
                        ),
                        "}",
                        |w| {
                            w.line(format!("{} = 1", state.name));
                        },
                    );
                });
            }
        });
    }

    /// A preview per width class, in both appearances, so nobody ships a phone-only design.
    fn previews(w: &mut Writer, component: &Component, ios_min: u32, tokens: &tokens::TokenSet) {
        let arguments = preview_arguments(component, tokens);
        w.comment(
            "// ",
            "Previews at every width class, in both appearances. A component that only looks \
             right on a phone fails here before it fails on a tablet.",
        );
        w.line("#if DEBUG");
        // The preview macro needs the iOS 17 SDK; below it the older provider does the same job.
        if ios_min >= 17 {
            for class in ir::WidthClass::REQUIRED {
                for scheme in ["light", "dark"] {
                    w.line(format!(
                        "#Preview(\"{} {} {}\", traits: .fixedLayout(width: {}, height: 800)) {{",
                        component.name,
                        class.as_str(),
                        scheme,
                        class.preview_width()
                    ));
                    w.indented(|w| {
                        // A component that takes children is generic over them, so a preview with
                        // none has nothing to infer from: it passes an empty view.
                        if component.takes_content() {
                            let slots = component.slot_names();
                            let empty = if slots.is_empty() {
                                if component.content_takes_index() {
                                    "{ _ in EmptyView() }".to_owned()
                                } else {
                                    "{ EmptyView() }".to_owned()
                                }
                            } else {
                                String::new()
                            };
                            wrap::call(
                                w,
                                format!("{}({arguments}) {empty}", component.name).trim_end(),
                            );
                        } else {
                            wrap::call(w, &format!("{}({arguments})", component.name));
                        }
                        w.indented(|w| w.line(format!(".preferredColorScheme(.{scheme})")));
                    });
                    w.line("}");
                }
            }
        } else {
            w.block(
                format!("struct {}_Previews: PreviewProvider {{", component.name),
                "}",
                |w| {
                    w.block("static var previews: some View {", "}", |w| {
                        w.block("Group {", "}", |w| {
                            for class in ir::WidthClass::REQUIRED {
                                for scheme in ["light", "dark"] {
                                    wrap::call(w, &format!("{}({arguments})", component.name));
                                    w.indented(|w| {
                                        w.line(format!(
                                            ".previewLayout(.fixed(width: {}, height: 800))",
                                            class.preview_width()
                                        ));
                                        w.line(format!(".preferredColorScheme(.{scheme})"));
                                        w.line(format!(
                                            ".previewDisplayName(\"{} {scheme}\")",
                                            class.as_str()
                                        ));
                                    });
                                }
                            }
                        });
                    });
                },
            );
        }
        w.line("#endif");
    }
}

/// Every Swift module a component's model types come from, without repeats.
///
/// A path with a slash or a leading `@` is a JavaScript package name, which Swift has no import
/// for; those types come from the app's own module, so nothing is imported for them.
fn imported_modules(component: &Component, context: &Context<'_>) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    // A project that names the module for this target has said it once for every component.
    let named = context.config.models.module(&Target::known(Target::IOS));
    for import in &component.imports {
        let module = named.unwrap_or(import.module.as_str()).trim();
        let is_swift_module = !module.is_empty()
            && !module.starts_with(['@', '.', '/'])
            && module
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '_');
        if is_swift_module && !found.iter().any(|existing| existing == module) {
            found.push(module.to_owned());
        }
    }
    found
}

/// The closure a declared event becomes, named for what it does.
/// The animation `SwiftUI` runs for each way a value turns.
///
/// A sweep goes round at an even pace; a breath eases in and out and comes back the way it went;
/// a badge arriving settles once with a spring, the way something landing does.
fn swift_turn(turning: ir::Turning, duration: &str) -> String {
    match turning {
        ir::Turning::Over => {
            format!(".linear(duration: {duration}).repeatForever(autoreverses: false)")
        }
        ir::Turning::Back => {
            format!(".easeInOut(duration: {duration}).repeatForever(autoreverses: true)")
        }
        ir::Turning::Once => format!(".spring(response: {duration}, dampingFraction: 0.58)"),
    }
}

/// The closure a declared event becomes, named for what it does.
pub fn callback_name(event: &str) -> String {
    lower_camel(&format!("on{}", upper_camel(event)))
}

/// A closure that does nothing with however many arguments it is handed.
///
/// Swift holds a closure to its arity, so `{ _ in }` is a closure of one argument and nothing else:
/// an event carrying two needs both ignored by name.
fn ignoring(arity: usize) -> String {
    if arity == 0 {
        return "{}".to_owned();
    }
    let ignored: Vec<&str> = std::iter::repeat_n("_", arity).collect();
    format!("{{ {} in }}", ignored.join(", "))
}

/// The generic a named slot stands behind: `mark` fills a `Mark`, which is how a reader of the
/// signature knows which block goes where.
fn generic_of(slot: &str) -> String {
    let mut chars = slot.chars();
    chars
        .next()
        .map(|first| first.to_uppercase().collect::<String>() + chars.as_str())
        .unwrap_or_default()
}

/// A Weft type as Swift.
pub fn swift_type(ty: &Type) -> String {
    match ty {
        Type::Text => "String".to_owned(),
        Type::Int => "Int".to_owned(),
        Type::Number => "Double".to_owned(),
        Type::Bool => "Bool".to_owned(),
        Type::Enum { cases } => {
            // A union of names is a string on the boundary, and the component compares it.
            let _ = cases;
            "String".to_owned()
        }
        Type::Model { name, .. } => name.clone(),
        Type::Token { kind } => kind.in_swift().to_owned(),
        Type::List { of } => format!("[{}]", swift_type(of)),
        Type::Optional { of } => format!("{}?", swift_type(of)),
        Type::Callback { params } => {
            let parameters: Vec<String> = params.iter().map(swift_type).collect();
            format!("({}) -> Void", parameters.join(", "))
        }
    }
}

/// The type a computed value has, which the check pass works out where it can.
fn computed_type(computed: &ir::Computed) -> String {
    computed
        .ty
        .as_ref()
        .map_or_else(|| "String".to_owned(), swift_type)
}

/// Arguments for a preview, which stand in for whatever the app would pass.
fn preview_arguments(component: &Component, tokens: &tokens::TokenSet) -> String {
    component
        .props
        .iter()
        .filter(|prop| !prop.is_optional())
        .map(|prop| format!("{}: {}", prop.name, placeholder(prop, tokens)))
        .collect::<Vec<_>>()
        .join(", ")
}

/// A stand-in value for a preview.
fn placeholder(prop: &Prop, tokens: &tokens::TokenSet) -> String {
    match &prop.ty {
        Type::Text => "\"Preview\"".to_owned(),
        Type::Int => "3".to_owned(),
        Type::Number => "1".to_owned(),
        Type::Bool => "true".to_owned(),
        Type::Enum { cases } => {
            format!("\"{}\"", cases.first().cloned().unwrap_or_default())
        }
        Type::List { .. } => "[]".to_owned(),
        // A model has no stand-in Weft can invent, so the app provides one.
        Type::Model { name, .. } => format!("{name}.weftPreview"),
        Type::Optional { .. } => "nil".to_owned(),
        // A token has a type of its own on this platform, so a bare number stands in for none of
        // them: a preview needs a colour where a colour is asked for.
        // The stand-in is a token the project actually has, and one that is the same at every
        // width: a token that varies is a function of the measurement on this platform, and a
        // preview has no parent to measure.
        Type::Token { kind } => match tokens
            .in_group(*kind)
            .filter(|token| tokens.is_uniform(token))
            .min()
            .or_else(|| tokens.in_group(*kind).min())
        {
            Some(token) => emit::TokenNames::qualified(token),
            None => "0".to_owned(),
        },
        Type::Callback { .. } => "{ _ in }".to_owned(),
    }
}

/// Whether a component's tree holds anything at all, used by the tests.
pub fn draws_anything(body: &Node) -> bool {
    body.element_count() > 0
}
