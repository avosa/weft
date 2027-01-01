//! The Compose emitter.
//!
//! Ordinary Kotlin composables in a Gradle module, generated against the SDK level and the
//! Compose version the project declares. Nothing from Weft ships inside the app.

mod expr;
mod support;
mod view;

use emit::{Writer, header, lower_camel, upper_camel};
use ir::{Component, Target, Type, WidthClass};
use plugin::{Context, Emitter, Generated, PackageContext, SupportContext, Toolchain};

/// Writes Jetpack Compose for a component.
pub struct Compose;

impl Emitter for Compose {
    /// A Gradle module, which is what a Compose consumer includes and depends on by name.
    fn packaged(
        &self,
        context: &PackageContext<'_>,
    ) -> Result<Vec<Generated>, Vec<diag::Diagnostic>> {
        let sdk = context
            .config
            .targets
            .version("android_min_sdk", "26")
            .major();
        let lines = [
            format!(
                "// Written by Weft {}. A module of generated composables, usable with no Weft \
                 installed.",
                context.weft_version
            ),
            "plugins {".to_owned(),
            "    id(\"com.android.library\")".to_owned(),
            "    id(\"org.jetbrains.kotlin.android\")".to_owned(),
            "    id(\"org.jetbrains.kotlin.plugin.compose\")".to_owned(),
            "}".to_owned(),
            String::new(),
            "android {".to_owned(),
            "    namespace = \"weft.generated\"".to_owned(),
            "    compileSdk = 36".to_owned(),
            format!("    defaultConfig {{ minSdk = {sdk} }}"),
            "    buildFeatures { compose = true }".to_owned(),
            "}".to_owned(),
            String::new(),
            "dependencies {".to_owned(),
            "    implementation(platform(\"androidx.compose:compose-bom:2026.12.00\"))".to_owned(),
            "    implementation(\"androidx.compose.material3:material3\")".to_owned(),
            "    implementation(\"androidx.compose.ui:ui-tooling-preview\")".to_owned(),
            "}".to_owned(),
        ];
        Ok(vec![Generated::new(
            "build.gradle.kts",
            format!("{}\n", lines.join("\n")),
        )])
    }

    fn output_under(&self) -> &'static str {
        "ui/src/main/kotlin/weft/generated"
    }

    /// Kotlin 2.5.0 released 2 December 2026. SDK 24 is the oldest Compose supports, and 37 is
    /// the newest level Weft knows.
    fn toolchains(&self) -> &[Toolchain] {
        &[
            Toolchain {
                key: "kotlin",
                oldest: "2.4",
                newest: "2.5",
                found_in: "the Gradle version catalog",

                default_to: "",
            },
            Toolchain {
                key: "compose_bom",
                oldest: "2025.01.00",
                newest: "2026.12.00",
                found_in: "the Gradle version catalog",

                default_to: "",
            },
            Toolchain {
                key: "android_min_sdk",
                oldest: "24",
                newest: "37",
                found_in: "the module's build file",

                default_to: "26",
            },
        ]
    }

    fn target(&self) -> Target {
        Target::known(Target::ANDROID)
    }

    fn extension(&self) -> &'static str {
        "kt"
    }

    fn min_touch_target(&self) -> f32 {
        48.0
    }

    fn describe(&self) -> String {
        "Composable functions in a Gradle module".to_owned()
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
        w.line(format!("package {}", support::package(context.config)));
        w.blank();
        for import in imports(component, context) {
            w.line(format!("import {import}"));
        }
        w.blank();

        if let Some(doc) = &component.doc {
            // Kotlin documents with KDoc, which is a block comment rather than a line one.
            w.block_comment("/**", " * ", " */", doc);
        }
        w.line("@Composable");
        w.line(format!("fun {}(", component.name));
        w.indented(|w| {
            for parameter in Self::parameters(component) {
                w.line(format!("{parameter},"));
            }
        });
        w.line(") {");
        w.indented(|w| {
            Self::state(w, component);
            Self::body(w, context);
        });
        w.line("}");

        w.blank();
        Self::previews(&mut w, component, context);

        Ok(vec![Generated::new(
            format!("{}.kt", component.name),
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

impl Compose {
    /// The parameters a composable takes: its props, then a lambda per event.
    fn parameters(component: &Component) -> Vec<String> {
        let mut out = Vec::new();
        // Kotlin reads a call positionally until the first default, so everything required comes
        // first: a caller should not have to name an argument that has no alternative.
        for prop in component.props.iter().filter(|prop| !prop.is_optional()) {
            out.push(format!(
                "{}: {}",
                expr::safe(&prop.name),
                kotlin_type(&prop.ty)
            ));
        }
        for prop in component.props.iter().filter(|prop| prop.is_optional()) {
            let value = prop
                .default
                .as_ref()
                .map_or_else(|| "null".to_owned(), expr::write);
            // Kotlin reads `20` as an `Int`, and an `Int` is not a `Double`. A whole number
            // standing for a length says so.
            let value = if prop.ty == Type::Number && !value.contains('.') {
                format!("{value}.0")
            } else {
                value
            };
            out.push(format!(
                "{}: {} = {value}",
                expr::safe(&prop.name),
                kotlin_type(&prop.ty)
            ));
        }
        for event in &component.events {
            // A payload the author named keeps its name, which Kotlin writes in the lambda type.
            // One Weft never named is left as a bare type.
            let parameters: Vec<String> = event
                .params
                .iter()
                .enumerate()
                .map(|(i, param)| {
                    if param.name == format!("value{i}") {
                        kotlin_type(&param.ty)
                    } else {
                        format!("{}: {}", param.name, kotlin_type(&param.ty))
                    }
                })
                .collect();
            // A lambda of no arguments is `{}`; one that takes arguments has to name them, even
            // to ignore them, or Kotlin reads `{}` as a lambda of the wrong shape.
            out.push(format!(
                "{}: ({}) -> Unit = {}",
                callback_name(&event.name),
                parameters.join(", "),
                ignoring(event.params.len())
            ));
        }
        let slots = component.slot_names();
        // Several named slots and nothing nameless: a trailing block would land on whichever
        // slot happened to be declared last, silently, and a caller writing one means the main
        // content. So nothing is trailing — the modifier closes the list and a trailing block is
        // a compile error, which makes the caller name the slot. An application once put its
        // whole shell into a side column a phone never draws this way.
        let closes_with_modifier = slots.len() > 1 && !component.takes_content();
        if !closes_with_modifier {
            // Every composable takes a modifier, because positioning one is the caller's to do
            // and Compose has no other way to say it.
            out.push("modifier: Modifier = Modifier".to_owned());
        }
        // The children a caller passes go last, so a call site writes them as a trailing block.
        // A component can take both: a pile names its mark and fills a slot per face, so the
        // nameless one is declared beside the named ones rather than instead of them.
        if component.takes_content() {
            // A slot drawn once per item is handed which item it is drawing.
            if component.content_takes_index() {
                out.push("content: @Composable (Int) -> Unit = {}".to_owned());
            } else {
                out.push(format!(
                    "content: @Composable {}() -> Unit = {{}}",
                    scope_of(slot_scope(component, None))
                ));
            }
        }
        // One block per named slot. With one slot it is the trailing block; with several, every
        // one is filled by name.
        for name in &slots {
            out.push(format!(
                "{name}: @Composable {}() -> Unit = {{}}",
                scope_of(slot_scope(component, Some(name)))
            ));
        }
        if closes_with_modifier {
            out.push("modifier: Modifier = Modifier".to_owned());
        }
        out
    }

    /// Local state and derived values.
    /// A beat that runs each time something becomes true, and at no other moment: not while it
    /// stays true, not when it goes false, and not on the first composition with it already true,
    /// which is why what it was last is remembered. Nothing the platform offers can tell becoming
    /// true from going false, so the beat is run by hand.
    fn beat_on(w: &mut Writer, name: &str, said: &str, span: &str) {
        let beat = format!("{name}Beat");
        let was = format!("{name}Was");
        let still = format!("{name}Still");
        w.line(format!("val {beat} = remember {{ Animatable(0f) }}"));
        w.line(format!(
            "var {was} by remember {{ mutableStateOf({said}) }}"
        ));
        // What the reader asked for is read where a composable may read it, not inside the effect
        // that runs the beat: the effect is a coroutine, and nothing composable may be read there.
        w.line(format!("val {still} = weftStillPreferred"));
        w.block(format!("LaunchedEffect({said}) {{"), "}", |w| {
            w.block(format!("if ({said} && !{was} && !{still}) {{"), "}", |w| {
                w.line(format!("{beat}.snapTo(0f)"));
                w.line(format!(
                    "{beat}.animateTo(1f, WeftEase.settle(({span}).toInt()))"
                ));
            });
            w.line(format!("{was} = {said}"));
        });
        w.line(format!("val {name} = {beat}.value.toDouble()"));
    }

    fn state(w: &mut Writer, component: &Component) {
        for state in &component.state {
            // A value that keeps turning is Compose's own endless transition, which hands back
            // where the turn has got to. Somebody who asked for less movement is given the value
            // at rest instead, so nothing on the screen moves.
            if let ir::Expr::Turn {
                duration,
                turning,
                after,
                share,
                on,
                ..
            } = &state.initial
            {
                let span = expr::write(duration);
                // A share of the turn, worked out in this platform's own unit: a duration here is
                // already whole milliseconds, so the share multiplies it.
                let waited = after.as_ref().map(|after| expr::write(after)).or_else(|| {
                    share
                        .as_ref()
                        .map(|share| format!("({span}) * ({})", expr::write(share)))
                });
                // A value that goes once is an ordinary animation settling at its end; one that
                // keeps going is the endless transition, restarting or reversing.
                if let Some(on) = on {
                    Self::beat_on(w, &state.name, &expr::write(on), &span);
                    continue;
                }
                // A turn that goes once settles like a spring, the curve SwiftUI draws for it; a
                // wait before it is a delay in the same effect, since a spring takes no delay.
                if *turning == ir::Turning::Once {
                    let beat = format!("{}Beat", state.name);
                    let still = format!("{}Still", state.name);
                    w.line(format!("val {beat} = remember {{ Animatable(0f) }}"));
                    w.line(format!("val {still} = weftStillPreferred"));
                    w.block("LaunchedEffect(Unit) {", "}", |w| {
                        w.block(format!("if (!{still}) {{"), "}", |w| {
                            if let Some(after) = &waited {
                                w.line(format!("delay(({after}).toLong())"));
                            }
                            w.line(format!(
                                "{beat}.animateTo(1f, WeftEase.settle(({span}).toInt()))"
                            ));
                        });
                    });
                    w.line(format!("val {} = {beat}.value.toDouble()", state.name));
                    continue;
                }
                let (mode, easing) = if *turning == ir::Turning::Back {
                    ("Reverse", "WeftEase.inOut")
                } else {
                    ("Restart", "LinearEasing")
                };
                w.line(format!(
                    "val {} = if (weftStillPreferred) 0.0 else",
                    state.name
                ));
                w.indented(|w| {
                    w.line("rememberInfiniteTransition(label = \"turn\").animateFloat(");
                    w.indented(|w| {
                        w.line("initialValue = 0f,");
                        w.line("targetValue = 1f,");
                        w.line(match &waited {
                            Some(after) => format!(
                                "animationSpec = infiniteRepeatable(tween(({span}).toInt(), \
                                 easing = {easing}), RepeatMode.{mode}, \
                                 StartOffset(({after}).toInt())),"
                            ),
                            None => format!(
                                "animationSpec = infiniteRepeatable(tween(({span}).toInt(), \
                                 easing = {easing}), RepeatMode.{mode}),"
                            ),
                        });
                        w.line("label = \"turn\",");
                    });
                    w.line(").value.toDouble()");
                });
                continue;
            }
            // State that starts empty says nothing about what it will hold, so the type is
            // written on the call. State that starts from a value already says it.
            let held = if matches!(state.initial, ir::Expr::Nothing { .. }) {
                format!("<{}>", kotlin_type(&state.ty))
            } else {
                String::new()
            };
            w.line(format!(
                "var {} by remember {{ mutableStateOf{held}({}) }}",
                state.name,
                expr::write(&state.initial)
            ));
        }
        for computed in &component.computed {
            // A derived value is recomputed only when what it reads changes.
            w.line(format!(
                "val {} = {}",
                computed.name,
                expr::write(&computed.expr)
            ));
        }
        if !component.state.is_empty() || !component.computed.is_empty() {
            w.blank();
        }
    }

    /// The composable's body, inside a width reader when anything in it adapts.
    fn body(w: &mut Writer, context: &Context<'_>) {
        let component = context.component;
        let responsive = component.reads_parent_width()
            || !emit::varying_tokens(context.tokens, component).is_empty();
        let view = view::View {
            root: true,
            adapters: context.adapters,
            tokens: context.tokens,
            optionals: &component.optional_names(),
            texts: &component.text_names(),
            lengths: &component.length_names(),
            numbers: &component.number_names(),
            in_box: false,
            along: view::Along::None,
        };
        // The space the parent gave, not the window, so a component adapts to its container. A
        // component that switches on the window asks for a second reader for that.
        let window = component.reads_window_width();
        let inner = |w: &mut Writer| {
            if window {
                w.block("WeftWindowWidthReader { weftWindowWidth ->", "}", |w| {
                    view.node(w, &component.body, false);
                });
            } else {
                view.node(w, &component.body, false);
            }
        };
        if responsive {
            w.block("WeftWidthReader { weftWidth ->", "}", inner);
        } else {
            inner(w);
        }
    }

    /// A preview per width class, in both appearances.
    fn previews(w: &mut Writer, component: &Component, context: &Context<'_>) {
        let arguments = preview_arguments(component, context.tokens);
        w.comment(
            "// ",
            "Previews at every width class, in both appearances. A component that only looks \
             right on a phone fails here before it fails on a tablet.",
        );
        for class in WidthClass::REQUIRED {
            for (scheme, dark) in [("Light", "false"), ("Dark", "true")] {
                w.line(format!(
                    "@Preview(name = \"{} {} {scheme}\", widthDp = {}, showBackground = true)",
                    component.name,
                    class.as_str(),
                    class.preview_width()
                ));
                w.line("@Composable");
                w.line(format!(
                    "private fun {}{}{scheme}Preview() {{",
                    component.name,
                    upper_camel(class.as_str())
                ));
                w.indented(|w| {
                    w.block(format!("WeftTheme(dark = {dark}) {{"), "}", |w| {
                        // The preview call wraps the way every other call does: a component with a
                        // dozen props is a dozen stand-ins, and they read down the margin.
                        view::write_call(w, &component.name, &arguments);
                    });
                });
                w.line("}");
                w.blank();
            }
        }
        let _ = context;
    }
}

/// Whether any fill this component draws names a gradient inside an expression, which is the one
/// case a colour beside it has to be read as a brush.
fn mixes_a_fill(component: &Component) -> bool {
    let mut found = false;
    component.body.visit(&mut |node| {
        if let ir::Node::Element { element } = node
            && let Some(attribute) = element.attribute("background")
            && let Some(ir::Value::Expr { expr }) = attribute.value.base()
            && crate::expr::mixes_a_fill(expr)
        {
            found = true;
        }
    });
    found
}

/// Every import the attributes a component carries ask for.
/// The scope types the component's slots are typed with: a slot under an `HStack` takes `RowScope`,
/// one under a `VStack` `ColumnScope`.
fn scope_imports(component: &Component) -> Vec<&'static str> {
    let scoped: Vec<Option<ir::Primitive>> = std::iter::once(slot_scope(component, None))
        .filter(|_| component.takes_content() && !component.content_takes_index())
        .chain(
            component
                .slot_names()
                .iter()
                .map(|name| slot_scope(component, Some(name))),
        )
        .collect();
    let mut out = Vec::new();
    if scoped.contains(&Some(ir::Primitive::HStack)) {
        out.push("androidx.compose.foundation.layout.RowScope");
    }
    if scoped.contains(&Some(ir::Primitive::VStack)) {
        out.push("androidx.compose.foundation.layout.ColumnScope");
    }
    out
}

fn attribute_imports(component: &Component) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut add = |import: &str| out.push(import.to_owned());
    if mentions(component, "background") {
        add("androidx.compose.foundation.background");
        // A fill that is a gradient on one branch and a colour on another reads the colour as the
        // single-stop brush it already is, because Compose will not unify the two types.
        if mixes_a_fill(component) {
            add("androidx.compose.ui.graphics.SolidColor");
        }
    }
    if mentions(component, "border") {
        add("androidx.compose.foundation.border");
        add("androidx.compose.ui.unit.dp");
        add("androidx.compose.ui.graphics.RectangleShape");
    }
    // A length that may be nothing is written as a length not specified, which is a type of its own.
    if length_may_be_nothing(component) {
        add("androidx.compose.ui.unit.Dp");
    }
    for import in scope_imports(component) {
        add(import);
    }
    if mentions(component, "line-limit") {
        add("androidx.compose.ui.text.style.TextOverflow");
    }
    if mentions(component, "radius")
        || mentions(component, "corner-radius")
        || mentions(component, "radius-top")
        || mentions(component, "radius-bottom")
    {
        add("androidx.compose.foundation.shape.RoundedCornerShape");
        add("androidx.compose.ui.draw.clip");
    }
    if mentions(component, "opacity") || mentions(component, "visible") {
        add("androidx.compose.ui.draw.alpha");
    }
    // A share of the parent is the fill taken as a fraction, which is the same call. A component
    // whose only use of it was a share was written without the import it needs.
    if mentions(component, "width-share") {
        add("androidx.compose.foundation.layout.fillMaxWidth");
    }
    if mentions(component, "height-share") {
        add("androidx.compose.foundation.layout.fillMaxHeight");
    }
    // A share along the stack is a weight that moves, so it animates.
    if mentions(component, "width-share") || mentions(component, "height-share") {
        add("androidx.compose.animation.core.animateFloatAsState");
        add("androidx.compose.animation.core.tween");
    }
    for width in widths(component) {
        match width {
            ir::Width::Fill | ir::Width::FillWhen { .. } => {
                add("androidx.compose.foundation.layout.fillMaxWidth");
            }
            ir::Width::Max { .. } | ir::Width::GivenMax { .. } => {
                add("androidx.compose.foundation.layout.widthIn");
                add("androidx.compose.ui.unit.dp");
            }
            ir::Width::Fixed { .. } | ir::Width::Given { .. } => {
                add("androidx.compose.foundation.layout.width");
                add("androidx.compose.ui.unit.dp");
            }
            ir::Width::Fit => {}
        }
    }
    for height in sizes(component, "height") {
        match height {
            ir::Width::Fill | ir::Width::FillWhen { .. } => {
                add("androidx.compose.foundation.layout.fillMaxHeight");
            }
            ir::Width::Max { .. } | ir::Width::GivenMax { .. } => {
                add("androidx.compose.foundation.layout.heightIn");
                add("androidx.compose.ui.unit.dp");
            }
            ir::Width::Fixed { .. } | ir::Width::Given { .. } => {
                add("androidx.compose.foundation.layout.height");
                add("androidx.compose.ui.unit.dp");
            }
            ir::Width::Fit => {}
        }
    }
    if mentions(component, "weight") {
        add("androidx.compose.ui.text.font.FontWeight");
    }
    // Where an element says where its own frame holds it, the width is written as a wrap with
    // that alignment. The call was written and the import was not, so a component saying it did
    // not compile at all on this target — which the stand-ins the gate compiles against never
    // showed, because they carried the name themselves.
    if mentions(component, "frame-align") {
        add("androidx.compose.foundation.layout.wrapContentWidth");
        add("androidx.compose.ui.Alignment");
    }

    // A spacing written as a plain number is points, and Kotlin spells a point `.dp`.
    if literal_length(component) {
        add("androidx.compose.ui.unit.dp");
    }
    for name in semantics_imports(component) {
        add(name);
    }
    // Every composable Weft writes takes a modifier, because positioning one is the caller's to
    // do, so the type is always named.
    add("androidx.compose.ui.Modifier");
    // State held in a box is remembered and read through; a value that keeps turning is the
    // transition itself and needs none of that vocabulary.
    if component
        .state
        .iter()
        .any(|state| !matches!(state.initial, ir::Expr::Turn { .. }))
    {
        add("androidx.compose.runtime.getValue");
        add("androidx.compose.runtime.mutableStateOf");
        add("androidx.compose.runtime.remember");
        add("androidx.compose.runtime.setValue");
    }

    out
}

/// What the app itself provides: its translation helper, and the model types a component names.
fn app_imports(component: &Component, context: &Context<'_>) -> Vec<String> {
    let mut out = Vec::new();
    if component.translates()
        && let Some(module) = context
            .config
            .translations
            .module(&Target::known(Target::ANDROID))
    {
        out.push(module.to_owned());
    }
    out.extend(model_imports(component, context));
    // An adapter is the app's own, and the generated package is rarely the one it lives in.
    let package = context
        .config
        .adapters
        .module(&Target::known(Target::ANDROID));
    for symbol in used_adapters(component, context) {
        // An adapter that names its own package says where it lives; a bare name lives where the
        // project says the app keeps its components.
        if symbol.contains('.') {
            out.push(symbol);
        } else if let Some(package) = package {
            out.push(format!("{package}.{symbol}"));
        }
    }
    // A measurement an adapter takes is written in this target's own unit, which is a point
    // written as `.dp`; the unit needs the import whether or not anything else in the component
    // carries a length of its own.
    if adapter_length(component, context) {
        out.push("androidx.compose.ui.unit.dp".to_owned());
    }
    out
}

/// Every adapter this component uses, by the symbol this target calls it, in a stable order.
fn used_adapters(component: &Component, context: &Context<'_>) -> Vec<String> {
    let target = Target::known(Target::ANDROID);
    let mut found: Vec<String> = Vec::new();
    component.body.visit(&mut |node| {
        if let ir::Node::Element { element } = node
            && let ir::ElementKind::Component { name } = &element.kind
            && !context.siblings.iter().any(|sibling| sibling.name == *name)
            && let Some(symbol) = context
                .adapters
                .get(name)
                .and_then(|adapter| adapter.symbol(&target))
            && !found.iter().any(|known| known == symbol)
        {
            found.push(symbol.to_owned());
        }
    });
    found.sort();
    found
}

/// Every model type the component uses, imported from the package the project names.
///
/// Kotlin imports the type rather than the package it is in, and a name that is not a Kotlin
/// package, such as a JavaScript one, means the model comes from the app's own package.
fn model_imports(component: &Component, context: &Context<'_>) -> Vec<String> {
    let named = context
        .config
        .models
        .module(&Target::known(Target::ANDROID));
    let mut out = Vec::new();
    for import in &component.imports {
        let module = named.unwrap_or(import.module.as_str()).trim();
        let is_kotlin_package = !module.is_empty()
            && module
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '.');
        if is_kotlin_package {
            out.push(format!("{module}.{}", import.name));
        }
    }
    out
}

/// Every import the generated file needs, and nothing it does not.
///
/// Kotlin warns on an unused import, so the list follows what the component actually uses rather
/// than covering everything a component might.
/// What a lazy container needs in scope: a column of items, or a grid of them.
fn lazy_imports(component: &Component) -> Vec<&'static str> {
    let mut out = Vec::new();
    if holds(component, ir::Primitive::List) {
        out.extend([
            "androidx.compose.foundation.lazy.LazyColumn",
            "androidx.compose.foundation.lazy.items",
            "androidx.compose.foundation.lazy.itemsIndexed",
        ]);
    }
    if holds(component, ir::Primitive::Grid) {
        out.extend([
            "androidx.compose.foundation.layout.Arrangement",
            "androidx.compose.foundation.lazy.grid.GridCells",
            "androidx.compose.foundation.lazy.grid.LazyVerticalGrid",
            "androidx.compose.foundation.lazy.grid.items",
            "androidx.compose.foundation.lazy.grid.itemsIndexed",
        ]);
    }
    out
}

/// What a component that moves needs in scope.
const MOTION_IMPORTS: [&str; 5] = [
    "androidx.compose.animation.AnimatedContent",
    "androidx.compose.animation.core.tween",
    "androidx.compose.animation.fadeIn",
    "androidx.compose.animation.fadeOut",
    "androidx.compose.animation.togetherWith",
];

/// What each way of turning brings with it, for a component that keeps a value moving. A value
/// that goes once is an ordinary animation; one that keeps going is the endless transition; and
/// one that waits on something becoming true is run by hand, because nothing else can tell
/// becoming true from going false.
fn turning_imports(component: &Component) -> Vec<&'static str> {
    let ways: Vec<ir::Turning> = component
        .state
        .iter()
        .filter_map(|state| match state.initial {
            ir::Expr::Turn { turning, .. } => Some(turning),
            _ => None,
        })
        .collect();
    let waits = component
        .state
        .iter()
        .any(|state| matches!(&state.initial, ir::Expr::Turn { on: Some(_), .. }));
    let mut out = Vec::new();
    if waits {
        out.push("androidx.compose.animation.core.Animatable");
        out.push("androidx.compose.runtime.LaunchedEffect");
        out.push("androidx.compose.runtime.getValue");
        out.push("androidx.compose.runtime.mutableStateOf");
        out.push("androidx.compose.runtime.remember");
        out.push("androidx.compose.runtime.setValue");
    }
    let once_plain = component.state.iter().any(|state| {
        matches!(
            &state.initial,
            ir::Expr::Turn {
                turning: ir::Turning::Once,
                on: None,
                ..
            }
        )
    });
    if once_plain {
        out.push("androidx.compose.animation.core.Animatable");
        out.push("androidx.compose.runtime.LaunchedEffect");
        out.push("androidx.compose.runtime.remember");
    }
    let once_waits = component.state.iter().any(|state| {
        matches!(
            &state.initial,
            ir::Expr::Turn { turning: ir::Turning::Once, on: None, after, share, .. }
                if after.is_some() || share.is_some()
        )
    });
    if once_waits {
        out.push("kotlinx.coroutines.delay");
    }
    if ways.contains(&ir::Turning::Over) {
        out.push("androidx.compose.animation.core.LinearEasing");
    }
    if ways.iter().any(|way| *way != ir::Turning::Once) {
        out.push("androidx.compose.animation.core.RepeatMode");
        out.push("androidx.compose.animation.core.animateFloat");
        out.push("androidx.compose.animation.core.infiniteRepeatable");
        out.push("androidx.compose.animation.core.StartOffset");
        out.push("androidx.compose.animation.core.rememberInfiniteTransition");
        out.push("androidx.compose.animation.core.tween");
    }
    out
}

fn imports(component: &Component, context: &Context<'_>) -> Vec<String> {
    use ir::Primitive;

    let mut out = vec![
        "androidx.compose.runtime.Composable".to_owned(),
        "androidx.compose.ui.tooling.preview.Preview".to_owned(),
    ];
    let mut add = |import: &str| out.push(import.to_owned());

    if holds(component, Primitive::VStack) || holds(component, Primitive::Scroll) {
        add("androidx.compose.foundation.layout.Column");
    }
    if holds(component, Primitive::HStack) {
        add("androidx.compose.foundation.layout.Row");
    }
    if holds(component, Primitive::ZStack) || covers(component) || boxed_slot(component) {
        // What an element draws over itself is a box holding both, so an overlay calls one even
        // where nothing in the component is written as a stack; so does a slot asking for room.
        add("androidx.compose.foundation.layout.Box");
        add("androidx.compose.ui.Alignment");
    }
    if holds(component, Primitive::Text) {
        add("androidx.compose.material3.Text");
    }
    for import in gesture_imports(component) {
        add(import);
    }
    for import in button_imports(component) {
        add(import);
    }
    if holds(component, Primitive::Spacer) {
        add("androidx.compose.foundation.layout.Spacer");
        add("androidx.compose.foundation.layout.Arrangement");
    }
    // How far apart a paragraph's lines sit, and how far apart its letters do, are text units
    // rather than dimensions: Compose spells them `sp`, which scales with the reader's own type.
    if mentions(component, "line-spacing") || mentions(component, "tracking") {
        add("androidx.compose.ui.unit.sp");
    }
    if holds(component, Primitive::Divider) {
        add("androidx.compose.material3.HorizontalDivider");
        add("androidx.compose.ui.unit.dp");
    }
    if holds(component, Primitive::Progress) {
        add("androidx.compose.foundation.layout.size");
        add("androidx.compose.ui.unit.dp");
    }
    for name in lazy_imports(component) {
        add(name);
    }
    if mentions(component, "motion") {
        for name in MOTION_IMPORTS {
            add(name);
        }
    }

    for name in scroll_imports(component) {
        add(name);
    }
    for name in placement_imports(component) {
        add(name);
    }
    // The same word reaches Compose as two different types: a box aligns its children with
    // Alignment, a paragraph aligns its lines with TextAlign.
    if aligns(component, false) || has_stack(component) {
        add("androidx.compose.ui.Alignment");
    }
    if aligns(component, true) || sized_text(component, "width") {
        add("androidx.compose.ui.text.style.TextAlign");
    }
    // A text held to a stated height sits halfway down it, which is a layout modifier of its own.
    if sized_text(component, "height") {
        add("androidx.compose.foundation.layout.wrapContentHeight");
        add("androidx.compose.ui.Alignment");
    }
    // A prop whose type is a design token names a Kotlin type, which needs its own import even
    // when nothing in the body names one of that kind.
    for prop in &component.props {
        if let ir::Type::Token { kind } = prop.ty
            && let Some(import) = kind.kotlin_import()
        {
            add(import);
        }
    }
    for import in turning_imports(component) {
        add(import);
    }
    // A spacer in a box fills it, which is a layout modifier of its own.
    if spacer_in_box(component) {
        add("androidx.compose.foundation.layout.fillMaxSize");
    }
    if mentions(component, "aspect") {
        add("androidx.compose.foundation.layout.aspectRatio");
    }
    // Every side names the one modifier, so any of them needs the same import.
    if [
        "padding",
        "padding-x",
        "padding-y",
        "padding-top",
        "padding-bottom",
        "padding-leading",
        "padding-trailing",
    ]
    .iter()
    .any(|name| mentions(component, name))
    {
        add("androidx.compose.foundation.layout.padding");
        add("androidx.compose.ui.unit.dp");
    }
    out.extend(attribute_imports(component));
    out.extend(app_imports(component, context));

    out.sort();
    out.dedup();
    out
}

/// Every width any element asks for.
/// Whether a row or column was given a measure along its own axis, which is written as a centred
/// arrangement and needs its import whether or not a spacing asked for it.
fn centres_along(component: &Component) -> bool {
    let mut found = false;
    component.body.visit(&mut |node| {
        if let ir::Node::Element { element } = node {
            let axis = match element.kind.primitive() {
                Some(ir::Primitive::HStack) => "width",
                Some(ir::Primitive::VStack) => "height",
                _ => return,
            };
            if element.attribute("frame-align").is_none()
                && element.attribute(axis).is_some_and(|attribute| {
                    !matches!(
                        attribute.value.base(),
                        Some(ir::Value::Width {
                            width: ir::Width::Fit
                        })
                    )
                })
            {
                found = true;
            }
        }
    });
    found
}

fn widths(component: &Component) -> Vec<ir::Width> {
    sizes(component, "width")
}

/// The sizes written on one axis, which is what decides the layout imports.
fn sizes(component: &Component, axis: &str) -> Vec<ir::Width> {
    let mut found = Vec::new();
    component.body.visit(&mut |node| {
        if let ir::Node::Element { element } = node
            && let Some(attribute) = element.attribute(axis)
        {
            for (_, value) in attribute.value.entries() {
                if let ir::Value::Width { width } = value {
                    found.push(width.clone());
                }
            }
        }
    });
    found
}

/// Whether a spacer sits in a box, which is the one place it fills rather than taking a weight.
fn spacer_in_box(component: &Component) -> bool {
    fn walk(node: &ir::Node, in_box: bool) -> bool {
        match node {
            ir::Node::Element { element } => {
                let primitive = element.kind.primitive();
                if in_box && primitive == Some(ir::Primitive::Spacer) {
                    return true;
                }
                let inside = primitive == Some(ir::Primitive::ZStack);
                element.children.iter().any(|child| walk(child, inside))
            }
            ir::Node::Conditional {
                branches, fallback, ..
            } => {
                branches.iter().any(|branch| walk(&branch.body, in_box))
                    || fallback.as_ref().is_some_and(|node| walk(node, in_box))
            }
            ir::Node::Each { body, .. } => walk(body, in_box),
            ir::Node::Adaptive { arms, .. } => arms.entries().any(|(_, node)| walk(node, in_box)),
            ir::Node::Fragment { children, .. } => children.iter().any(|child| walk(child, in_box)),
            ir::Node::Text { .. } => false,
        }
    }
    walk(&component.body, false)
}

/// Whether the tree holds a stack, which always states how it aligns its children.
fn has_stack(component: &Component) -> bool {
    let mut found = false;
    component.body.visit(&mut |node| {
        if let ir::Node::Element { element } = node
            && element.kind.primitive().is_some_and(|primitive| {
                matches!(primitive, ir::Primitive::VStack | ir::Primitive::HStack)
            })
        {
            found = true;
        }
    });
    found
}

/// Whether anything in the tree aligns, on a paragraph or on a box.
fn aligns(component: &Component, text: bool) -> bool {
    let mut found = false;
    component.body.visit(&mut |node| {
        if let ir::Node::Element { element } = node
            && element.attribute("align").is_some()
            && (element.kind.primitive() == Some(ir::Primitive::Text)) == text
        {
            found = true;
        }
    });
    found
}

/// What a turn, a scale, a nudge and a shadow need imported, each only where the component asks
/// for it.
fn placement_imports(component: &Component) -> Vec<&'static str> {
    let mut out = Vec::new();
    if mentions(component, "scale") {
        out.push("androidx.compose.ui.draw.scale");
    }
    if mentions(component, "rotation") {
        out.push("androidx.compose.ui.draw.rotate");
    }
    if mentions(component, "nudge-x") || mentions(component, "nudge-y") {
        out.push("androidx.compose.foundation.layout.offset");
        out.push("androidx.compose.ui.unit.dp");
    }
    if mentions(component, "shadow") {
        out.push("androidx.compose.ui.draw.shadow");
        out.push("androidx.compose.ui.unit.dp");
        out.push("androidx.compose.ui.graphics.RectangleShape");
    }
    out
}

/// What a scroll, and the way its children are arranged, need imported.
fn scroll_imports(component: &Component) -> Vec<&'static str> {
    let mut out = Vec::new();
    if holds(component, ir::Primitive::Scroll) {
        out.push("androidx.compose.foundation.rememberScrollState");
        // Whichever ways it actually scrolls, and both where it does both: a strip of tabs over
        // a grid is one component with one of each, and asking only whether *any* of them goes
        // across named one import and left the other unresolved.
        let (across, down) = scroll_ways(component);
        if across {
            out.push("androidx.compose.foundation.horizontalScroll");
        }
        if down {
            out.push("androidx.compose.foundation.verticalScroll");
        }
    }
    if mentions(component, "spacing") || mentions(component, "anchor") || centres_along(component) {
        out.push("androidx.compose.foundation.layout.Arrangement");
    }
    // A scroll that follows its newest line rides its own state to the end as content arrives.
    if mentions(component, "anchor") {
        out.push("androidx.compose.runtime.LaunchedEffect");
        out.push("androidx.compose.ui.Alignment");
    }
    out
}

/// What the semantics a component states need imported, which is one per kind of statement.
fn semantics_imports(component: &Component) -> Vec<&'static str> {
    if !uses_semantics(component) {
        return Vec::new();
    }
    let mut out = vec!["androidx.compose.ui.semantics.semantics"];
    if labels_anything(component) {
        out.push("androidx.compose.ui.semantics.contentDescription");
    }
    if hides_anything(component) {
        out.push("androidx.compose.ui.semantics.clearAndSetSemantics");
    }
    if heads_anything(component) {
        out.push("androidx.compose.ui.semantics.heading");
    }
    if selects_anything(component) {
        out.push("androidx.compose.ui.semantics.selected");
    }
    // Where a thing falls in the order a reader walks the screen, which Compose says as an index
    // read inside a group.
    if orders_anything(component) {
        out.push("androidx.compose.ui.semantics.isTraversalGroup");
        out.push("androidx.compose.ui.semantics.traversalIndex");
    }
    // A hint says what activating the element does, which Compose carries as the label on the
    // click action rather than as a property of its own.
    if hints_anything(component) {
        out.push("androidx.compose.ui.semantics.onClick");
    }
    // What a thing reads as right now, which Compose says with a state of its own.
    if values_anything(component) {
        out.push("androidx.compose.ui.semantics.stateDescription");
    }
    out
}

/// Whether anything says where it falls in the order a reader walks the screen.
fn orders_anything(component: &Component) -> bool {
    let mut found = false;
    component.body.visit(&mut |node| {
        if let ir::Node::Element { element } = node
            && element.a11y.order.is_some()
        {
            found = true;
        }
    });
    found
}

/// Whether anything says what it reads as right now, which Compose spells as a state description.
fn values_anything(component: &Component) -> bool {
    let mut found = false;
    component.body.visit(&mut |node| {
        if let ir::Node::Element { element } = node
            && element.a11y.value.is_some()
        {
            found = true;
        }
    });
    found
}

/// Whether anything says what activating it does, which Compose spells as a click action.
fn hints_anything(component: &Component) -> bool {
    let mut found = false;
    component.body.visit(&mut |node| {
        if let ir::Node::Element { element } = node
            && element.a11y.hint.is_some()
        {
            found = true;
        }
    });
    found
}

/// Whether anything is given an accessibility label.
fn labels_anything(component: &Component) -> bool {
    let mut found = false;
    component.body.visit(&mut |node| {
        if let ir::Node::Element { element } = node
            && element.a11y.label.is_some()
            && element.kind.primitive() != Some(ir::Primitive::Image)
        {
            found = true;
        }
    });
    found
}

/// Whether anything is marked decorative.
/// Whether any element is a heading, which is its own import on Compose.
fn heads_anything(component: &Component) -> bool {
    let mut found = false;
    component.body.visit(&mut |node| {
        if let ir::Node::Element { element } = node
            && element.a11y.heading
        {
            found = true;
        }
    });
    found
}

/// Whether any element says it is the chosen one, which is its own import on Compose.
fn selects_anything(component: &Component) -> bool {
    let mut found = false;
    component.body.visit(&mut |node| {
        if let ir::Node::Element { element } = node
            && element.a11y.selected.is_some()
        {
            found = true;
        }
    });
    found
}

fn hides_anything(component: &Component) -> bool {
    let mut found = false;
    component.body.visit(&mut |node| {
        if let ir::Node::Element { element } = node
            && element.a11y.hidden
        {
            found = true;
        }
    });
    found
}

/// Whether a component's tree holds this primitive anywhere.
fn holds(component: &Component, primitive: ir::Primitive) -> bool {
    let mut found = false;
    component.body.visit(&mut |node| {
        if let ir::Node::Element { element } = node
            && element.kind.primitive() == Some(primitive)
        {
            found = true;
        }
    });
    found
}

/// Which ways this component scrolls: across, down, or both. Each way is an import of its own.
fn scroll_ways(component: &Component) -> (bool, bool) {
    let (mut across, mut down) = (false, false);
    component.body.visit(&mut |node| {
        if let ir::Node::Element { element } = node
            && element.kind.primitive() == Some(ir::Primitive::Scroll)
        {
            let sideways = element
                .attribute("axis")
                .is_some_and(|axis| format!("{axis:?}").contains("horizontal"));
            across |= sideways;
            down |= !sideways;
        }
    });
    (across, down)
}

/// Whether any element names this attribute.
/// Whether anything in the tree hands an adapter a measurement.
fn adapter_length(component: &Component, context: &Context<'_>) -> bool {
    let mut found = false;
    component.body.visit(&mut |node| {
        if let ir::Node::Element { element } = node
            && let Some(adapter) = context.adapters.get(element.kind.name())
            && element
                .attributes
                .iter()
                .any(|attribute| adapter.wants(&attribute.name) == pass::Wants::Length)
        {
            found = true;
        }
    });
    found
}

/// Whether anything in the tree draws something over itself.
fn covers(component: &Component) -> bool {
    let mut found = false;
    component.body.visit(&mut |node| {
        if let ir::Node::Element { element } = node
            && element.overlay.is_some()
        {
            found = true;
        }
    });
    found
}

/// Whether any text in the tree is held to a stated measure on this axis, which is what makes it
/// centre inside that measure the way the reference's frame does.
fn sized_text(component: &Component, axis: &str) -> bool {
    let mut found = false;
    component.body.visit(&mut |node| {
        if let ir::Node::Element { element } = node
            && element.kind.primitive() == Some(ir::Primitive::Text)
            && element.attribute(axis).is_some_and(|attribute| {
                // A filled side holds a text the way a stated one does, on either axis.
                matches!(
                    attribute.value.base(),
                    Some(ir::Value::Width {
                        width: ir::Width::Fixed { .. } | ir::Width::Given { .. } | ir::Width::Fill
                    })
                )
            })
        {
            found = true;
        }
    });
    found
}

/// The stack a slot sits in, where it sits in one directly: a block filled inside a row is a row's
/// block, so what the caller puts there can share the row the way the reference's children do.
/// Compose spells that as the scope the lambda carries, and a modifier that asks for a share of a
/// row is only reachable from inside it.
fn slot_scope(component: &Component, name: Option<&str>) -> Option<ir::Primitive> {
    fn walk(
        node: &ir::Node,
        within: Option<ir::Primitive>,
        name: Option<&str>,
        found: &mut Vec<Option<ir::Primitive>>,
    ) {
        match node {
            ir::Node::Element { element } => {
                if element.kind.primitive() == Some(ir::Primitive::Slot)
                    && element.slot_name() == name
                {
                    // A slot asking for room is drawn inside a box of its own, where the row or
                    // column around it is out of reach: the box takes that share, the slot none.
                    found.push(if slot_asks_for_room(element) {
                        None
                    } else {
                        within
                    });
                    return;
                }
                // Only a stack's own children sit in its scope: anything else in between, a
                // box or another component, is a lambda of its own with no row to share.
                let here = match element.kind.primitive() {
                    Some(stack @ (ir::Primitive::HStack | ir::Primitive::VStack)) => Some(stack),
                    _ => None,
                };
                for child in &element.children {
                    walk(child, here, name, found);
                }
            }
            // A branch or a repeat adds no box of its own: what is inside sits in the stack
            // around it.
            ir::Node::Conditional {
                branches, fallback, ..
            } => {
                for branch in branches {
                    walk(&branch.body, within, name, found);
                }
                if let Some(node) = fallback.as_deref() {
                    walk(node, within, name, found);
                }
            }
            ir::Node::Each { body, .. } => walk(body, within, name, found),
            _ => {}
        }
    }
    let mut found = Vec::new();
    walk(&component.body, None, name, &mut found);
    // A slot filled in more than one place, under a row here and a column there, is nobody's
    // child in particular: it carries no scope, and each place boxes it where it stands.
    let first = found.first().copied()?;
    found.iter().all(|scope| *scope == first).then_some(first)?
}

/// Whether a slot asks for room of its own: anything said about it beyond its name.
fn slot_asks_for_room(element: &ir::Element) -> bool {
    element
        .attributes
        .iter()
        .any(|attribute| !matches!(attribute.name.as_str(), "name" | "index" | "slot"))
}

/// Whether any slot asks for room of its own, which is written as a box around its call.
fn boxed_slot(component: &Component) -> bool {
    let mut found = false;
    component.body.visit(&mut |node| {
        if let ir::Node::Element { element } = node
            && element.kind.primitive() == Some(ir::Primitive::Slot)
            && slot_asks_for_room(element)
        {
            found = true;
        }
    });
    found
}

/// The scope a slot's lambda carries, written as Kotlin spells it before the arrow.
fn scope_of(stack: Option<ir::Primitive>) -> &'static str {
    match stack {
        Some(ir::Primitive::HStack) => "RowScope.",
        Some(ir::Primitive::VStack) => "ColumnScope.",
        _ => "",
    }
}

/// What a button needs in scope: a box that answers a tap with no ripple.
fn button_imports(component: &Component) -> Vec<&'static str> {
    if holds(component, ir::Primitive::Button) {
        vec![
            "androidx.compose.animation.core.animateFloatAsState",
            "androidx.compose.animation.core.tween",
            "androidx.compose.foundation.border",
            "androidx.compose.foundation.clickable",
            "androidx.compose.foundation.focusable",
            "androidx.compose.foundation.interaction.MutableInteractionSource",
            "androidx.compose.foundation.interaction.collectIsFocusedAsState",
            "androidx.compose.foundation.interaction.collectIsPressedAsState",
            "androidx.compose.foundation.layout.Box",
            "androidx.compose.runtime.getValue",
            "androidx.compose.ui.draw.alpha",
            "androidx.compose.foundation.layout.sizeIn",
            "androidx.compose.runtime.remember",
            "androidx.compose.ui.Alignment",
            "androidx.compose.ui.unit.dp",
        ]
    } else {
        Vec::new()
    }
}

/// What a button answering a second tap needs in scope: the detector and the input it reads.
fn gesture_imports(component: &Component) -> Vec<&'static str> {
    if answers(component, "double-tap") {
        vec![
            "androidx.compose.foundation.gestures.detectTapGestures",
            "androidx.compose.ui.input.pointer.pointerInput",
        ]
    } else {
        Vec::new()
    }
}

/// Whether any element answers the event.
fn answers(component: &Component, event: &str) -> bool {
    let mut found = false;
    component.body.visit(&mut |node| {
        if let ir::Node::Element { element } = node
            && element.handler(event).is_some()
        {
            found = true;
        }
    });
    found
}

fn mentions(component: &Component, name: &str) -> bool {
    let mut found = false;
    component.body.visit(&mut |node| {
        if let ir::Node::Element { element } = node
            && element.attribute(name).is_some()
        {
            found = true;
        }
    });
    found
}

/// Whether any length in the tree was written as a plain number rather than a token.
fn literal_length(component: &Component) -> bool {
    let mut found = false;
    component.body.visit(&mut |node| {
        if let ir::Node::Element { element } = node
            && let Some(attribute) = [
                "spacing",
                "padding",
                "padding-x",
                "padding-y",
                "padding-top",
                "padding-bottom",
                "padding-leading",
                "padding-trailing",
            ]
            .iter()
            .find_map(|name| element.attribute(name))
            && matches!(
                attribute.value.base(),
                Some(ir::Value::Expr {
                    expr: ir::Expr::Number { .. } | ir::Expr::Int { .. }
                })
            )
        {
            found = true;
        }
    });
    found
}

/// Whether anything in the tree says something to assistive technology.
fn uses_semantics(component: &Component) -> bool {
    let mut found = false;
    component.body.visit(&mut |node| {
        // An image says what it is through `contentDescription` on its own call, so it needs no
        // semantics block.
        if let ir::Node::Element { element } = node
            && !element.a11y.is_empty()
            && element.kind.primitive() != Some(ir::Primitive::Image)
        {
            found = true;
        }
    });
    found
}

/// The lambda a declared event becomes, named for what it does.
pub fn callback_name(event: &str) -> String {
    lower_camel(&format!("on{}", upper_camel(event)))
}

/// A lambda that does nothing with however many arguments it is handed.
pub fn ignoring(arity: usize) -> String {
    if arity == 0 {
        return "{}".to_owned();
    }
    let ignored: Vec<&str> = std::iter::repeat_n("_", arity).collect();
    format!("{{ {} -> }}", ignored.join(", "))
}

/// A Weft type as Kotlin.
pub fn kotlin_type(ty: &Type) -> String {
    match ty {
        // A union of names crosses the boundary as text, and the component compares it.
        Type::Text | Type::Enum { .. } => "String".to_owned(),
        Type::Int => "Int".to_owned(),
        Type::Number => "Double".to_owned(),
        Type::Bool => "Boolean".to_owned(),
        Type::Model { name, .. } => name.clone(),
        Type::Token { kind } => kind.in_kotlin().to_owned(),
        Type::List { of } => format!("List<{}>", kotlin_type(of)),
        Type::Optional { of } => format!("{}?", kotlin_type(of)),
        Type::Callback { params } => {
            let parameters: Vec<String> = params.iter().map(kotlin_type).collect();
            format!("({}) -> Unit", parameters.join(", "))
        }
    }
}

/// Arguments for a preview, which stand in for whatever the app would pass.
fn preview_arguments(component: &Component, tokens: &tokens::TokenSet) -> Vec<String> {
    component
        .props
        .iter()
        .filter(|prop| !prop.ty.is_optional())
        .map(|prop| {
            format!(
                "{} = {}",
                expr::safe(&prop.name),
                placeholder(&prop.ty, tokens)
            )
        })
        .collect()
}

/// A stand-in value for a preview.
fn placeholder(ty: &Type, tokens: &tokens::TokenSet) -> String {
    match ty {
        Type::Text => "\"Preview\"".to_owned(),
        Type::Int => "3".to_owned(),
        Type::Number => "1.0".to_owned(),
        Type::Bool => "true".to_owned(),
        Type::Enum { cases } => format!("\"{}\"", cases.first().cloned().unwrap_or_default()),
        Type::List { .. } => "emptyList()".to_owned(),
        // A model has no stand-in Weft can invent, so the app provides one.
        Type::Model { name, .. } => format!("{name}.weftPreview"),
        Type::Optional { .. } => "null".to_owned(),
        // A token has a type of its own on this platform, so a length stands in for none of the
        // others: a preview needs a colour where a colour is asked for.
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
            None => "0.dp".to_owned(),
        },
        Type::Callback { params } => ignoring(params.len()),
    }
}

/// Whether any attribute's value is a choice with nothing on one side: a cap a panel does without.
fn length_may_be_nothing(component: &Component) -> bool {
    let mut found = false;
    component.body.visit(&mut |node| {
        if let ir::Node::Element { element } = node {
            for attribute in &element.attributes {
                let expr = match attribute.value.base() {
                    Some(ir::Value::Expr { expr }) => Some(expr),
                    Some(ir::Value::Width {
                        width: ir::Width::Given { value } | ir::Width::GivenMax { value },
                    }) => Some(&**value),
                    _ => None,
                };
                if let Some(ir::Expr::Conditional {
                    then, otherwise, ..
                }) = expr
                    && (matches!(**then, ir::Expr::Nothing { .. })
                        || matches!(**otherwise, ir::Expr::Nothing { .. }))
                {
                    found = true;
                }
            }
        }
    });
    found
}
