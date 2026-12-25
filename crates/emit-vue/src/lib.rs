//! The Vue emitter.
//!
//! Plain Vue 3 single-file components with `<script setup lang="ts">`, and nothing
//! framework-specific in them: no router, no store, no app-level import. That is what makes the
//! output work unchanged in a plain Vite app, in Nuxt, in Quasar, in Storybook and under Vitest.

mod expr;
mod style;
mod support;
mod template;

use emit::{Writer, header, lower_camel, upper_camel};
use ir::{Prop, Target, Type};
use plugin::{Context, Emitter, Generated, SupportContext};

/// Writes Vue for a component.
pub struct Vue;

impl Emitter for Vue {
    fn target(&self) -> Target {
        Target::known(Target::WEB)
    }

    fn extension(&self) -> &'static str {
        "vue"
    }

    fn min_touch_target(&self) -> f32 {
        // Web has no rule of its own, so it takes the larger of the two native minimums.
        48.0
    }

    fn describe(&self) -> String {
        "Vue 3 single-file components, for Vite, Nuxt and anything built on Vue".to_owned()
    }

    fn emit(&self, context: &Context<'_>) -> Result<Vec<Generated>, Vec<diag::Diagnostic>> {
        let component = context.component;
        let mut out = Writer::new("  ");
        out.line("<!--");
        for line in header("", &component.source, context.weft_version, &self.target()).lines() {
            out.line(format!("  {}", line.trim()));
        }
        out.line("-->");
        Self::script(&mut out, context);
        out.blank();
        Self::template_block(&mut out, context);

        Ok(vec![Generated::new(
            format!("{}.vue", component.name),
            out.finish(),
        )])
    }

    fn emit_support(
        &self,
        context: &SupportContext<'_>,
    ) -> Result<Vec<Generated>, Vec<diag::Diagnostic>> {
        Ok(support::files(context, &self.target()))
    }
}

impl Vue {
    /// Everything the script imports: the app's helper, its models, siblings and the runtime.
    fn imports(w: &mut Writer, context: &Context<'_>, responsive: bool, runtime: &[&str]) {
        let component = context.component;
        // The app's own translation helper, from the module the project names.
        if component.translates()
            && let Some(module) = context
                .config
                .translations
                .module(&Target::known(Target::WEB))
        {
            w.line(format!("import {{ t }} from '{module}'"));
        }
        // A component Weft generates sits beside this file, so it is imported by file.
        for name in used_siblings(component, context.siblings) {
            w.line(format!("import {name} from './{name}.vue'"));
        }
        // An adapter is the app's own, and the web imports a component from a path. Where the
        // project says nothing, the app registers or auto-imports it the way it prefers.
        let directory = context.config.adapters.module(&Target::known(Target::WEB));
        for name in used_adapters(component, context) {
            // An adapter that names its own path says where it lives; a bare name lives where the
            // project says the app keeps its components.
            if name.contains('/') {
                let component = name.rsplit('/').next().unwrap_or(&name);
                let component = component.trim_end_matches(".vue");
                w.line(format!("import {component} from '{name}'"));
            } else if let Some(directory) = directory {
                w.line(format!("import {name} from '{directory}/{name}.vue'"));
            }
        }
        // A project that names the module for this target has said it once for every component.
        let named = context.config.models.module(&Target::known(Target::WEB));
        for import in &component.imports {
            let module = named.unwrap_or(import.module.as_str());
            if module.is_empty() {
                continue;
            }
            w.line(format!("import type {{ {} }} from '{module}'", import.name));
        }
        let window = component.reads_window_width();
        if responsive || window {
            let mut helpers: Vec<&str> = Vec::new();
            if responsive {
                helpers.push("useWeftWidth");
            }
            if window {
                helpers.push("useWeftWindowWidth");
            }
            if responsive {
                helpers.push("weftPick");
            }
            w.line(format!(
                "import {{ {} }} from './weft-width'",
                helpers.join(", ")
            ));
        }
        if !component.imports.is_empty() || !runtime.is_empty() || responsive || window {
            w.blank();
        }
    }

    /// The script block: imports, props, events, state and derived values.
    fn script(w: &mut Writer, context: &Context<'_>) {
        let component = context.component;
        let responsive = component.reads_parent_width()
            || !emit::varying_tokens(context.tokens, component).is_empty();

        w.line("<script setup lang=\"ts\">");
        let mut runtime: Vec<&str> = Vec::new();
        if !component.state.is_empty() {
            runtime.push("ref");
        }
        if !component.computed.is_empty() {
            runtime.push("computed");
        }
        if !runtime.is_empty() {
            w.line(format!("import {{ {} }} from 'vue'", runtime.join(", ")));
        }
        Self::imports(w, context, responsive, &runtime);
        // A component with no props declares none: Vue's own compiler cannot resolve a utility
        // type here, and a component that takes nothing has nothing to declare.
        if !component.props.is_empty() {
            let defaults: Vec<&Prop> = component
                .props
                .iter()
                .filter(|prop| prop.default.is_some())
                .collect();
            if defaults.is_empty() {
                w.line("const props = defineProps<{");
            } else {
                w.line("const props = withDefaults(defineProps<{");
            }
            w.indented(|w| {
                for prop in &component.props {
                    // An optional prop is marked once, by the question mark: writing
                    // `| undefined` as well says the same thing twice.
                    match &prop.ty {
                        Type::Optional { of } => {
                            w.line(format!("{}?: {}", prop.name, ts_type(of)));
                        }
                        ty if prop.default.is_some() => {
                            w.line(format!("{}?: {}", prop.name, ts_type(ty)));
                        }
                        ty => w.line(format!("{}: {}", prop.name, ts_type(ty))),
                    }
                }
            });
            if defaults.is_empty() {
                w.line("}>()");
            } else {
                // A value a caller may leave out is given here, so the template reads one name
                // whether it was passed or not.
                w.line("}>(), {");
                w.indented(|w| {
                    for prop in defaults {
                        let value = prop.default.as_ref().map_or_else(String::new, expr::write);
                        // Vue takes a list or an object default as a factory, so that every
                        // caller gets its own rather than sharing one the first of them can
                        // change under the rest.
                        let shared = matches!(prop.default, Some(ir::Expr::List { .. }));
                        if shared {
                            w.line(format!("{}: () => {value},", prop.name));
                        } else {
                            w.line(format!("{}: {value},", prop.name));
                        }
                    }
                });
                w.line("})");
            }
        }

        if !component.events.is_empty() {
            w.line("const emit = defineEmits<{");
            w.indented(|w| {
                for event in &component.events {
                    let payload: Vec<String> = event
                        .params
                        .iter()
                        .map(|param| format!("{}: {}", param.name, ts_type(&param.ty)))
                        .collect();
                    w.line(format!("{}: [{}]", event.name, payload.join(", ")));
                }
            });
            w.line("}>()");
        }

        for state in &component.state {
            w.line(format!(
                "const {} = ref({})",
                state.name,
                expr::write(&state.initial)
            ));
        }
        for computed in &component.computed {
            w.line(format!(
                "const {} = computed(() => {})",
                computed.name,
                expr::write(&computed.expr)
            ));
        }
        if responsive {
            w.line("const weftWidth = useWeftWidth()");
        }
        if component.reads_window_width() {
            w.line("const weftWindowWidth = useWeftWindowWidth()");
        }
        w.line("</script>");
    }

    /// The template block.
    fn template_block(w: &mut Writer, context: &Context<'_>) {
        let writer = template::Template {
            adapters: context.adapters,
            optionals: &context.component.optional_names(),
            name: &context.component.name,
        };
        w.line("<template>");
        w.indented(|w| writer.root(w, &context.component.body));
        w.line("</template>");
    }
}

/// The emit handler a declared event becomes, for documentation and tests.
pub fn callback_name(event: &str) -> String {
    lower_camel(&format!("on{}", upper_camel(event)))
}

/// Every adapter this component uses, by the symbol this target calls it, in a stable order.
fn used_adapters(component: &ir::Component, context: &Context<'_>) -> Vec<String> {
    let target = Target::known(Target::WEB);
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

/// Every sibling component this one actually uses, in a stable order.
fn used_siblings(component: &ir::Component, siblings: &[ir::Component]) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    component.body.visit(&mut |node| {
        if let ir::Node::Element { element } = node
            && let ir::ElementKind::Component { name } = &element.kind
            && siblings.iter().any(|sibling| sibling.name == *name)
            && !found.contains(name)
        {
            found.push(name.clone());
        }
    });
    found.sort();
    found
}

/// A Weft type as TypeScript.
pub fn ts_type(ty: &Type) -> String {
    match ty {
        Type::Text => "string".to_owned(),
        // A count is a `number` to the browser; the alias the generated file declares is what a
        // Vue source writes to mean one, and both spellings are the same type at runtime.
        Type::Int | Type::Number => "number".to_owned(),
        Type::Bool => "boolean".to_owned(),
        Type::Enum { cases } => cases
            .iter()
            .map(|case| format!("'{case}'"))
            .collect::<Vec<_>>()
            .join(" | "),
        Type::Model { name, .. } => name.clone(),
        // A design token has a type of its own on every platform and none in TypeScript, where a
        // colour and a word are both a string. Each kind is named, the way a whole number is
        // named `Whole`: it is a string to the browser and a colour to a phone, and without the
        // name a colour prop read back as a word and lost its token default.
        Type::Token { kind } => kind.written().to_owned(),
        Type::List { of } => format!("{}[]", ts_type(of)),
        Type::Optional { of } => format!("{} | undefined", ts_type(of)),
        Type::Callback { params } => {
            let parameters: Vec<String> = params
                .iter()
                .enumerate()
                .map(|(i, param)| format!("value{i}: {}", ts_type(param)))
                .collect();
            format!("({}) => void", parameters.join(", "))
        }
    }
}
