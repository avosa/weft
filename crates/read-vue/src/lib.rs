//! The Vue reader: a strict subset of Vue single-file components, into the Weft IR.
//!
//! A `*.ui.vue` file holds a `<template>` of Weft primitives and registered components, and a
//! `<script setup lang="ts">` of props, events, local state and derived values. Anything outside
//! the subset is a diagnostic that names the allowed alternative.

mod expr;
mod script;
mod sfc;
mod template;

use std::path::Path;

use diag::{Code, Diagnostic, Report, SourceFile};
use ir::{Component, Language};

pub use expr::Scope;

/// Read one component. Returns `None` when something stopped the read; the report says what.
pub fn read(path: &Path, text: &str, report: &mut Report) -> Option<Component> {
    report.add_source(SourceFile::new(path, text));

    let (blocks, problems) = sfc::split(path, text);
    report.extend(problems);

    let Some(script_block) = blocks.script.filter(|b| b.has("setup")) else {
        report.push(
            Diagnostic::error(Code::MissingScript)
                .message("this component has no `<script setup>` block")
                .at(path, diag::Span::ZERO, "here")
                .help("add `<script setup lang=\"ts\">`, even when the component takes nothing"),
        );
        return None;
    };
    let Some(template_block) = blocks.template else {
        report.push(
            Diagnostic::error(Code::MissingTemplate)
                .message("this component has no `<template>` block")
                .at(path, diag::Span::ZERO, "here")
                .help("add a `<template>` holding one root element"),
        );
        return None;
    };

    for style in &blocks.styles {
        report.push(
            Diagnostic::error(Code::FreeFormStyle)
                .message("a Weft component has no `<style>` block")
                .at(path, style.span, "styling written here")
                .help("use token props such as `:background=\"color.surface\"`"),
        );
    }

    // The script is TypeScript, because every prop's type is what the generated Swift and Kotlin
    // signatures are built from.
    if !matches!(script_block.attribute("lang"), Some("ts" | "typescript")) {
        report.push(
            Diagnostic::error(Code::MissingScript)
                .message("a Weft script is TypeScript")
                .at(path, script_block.span, "declared here")
                .help("write `<script setup lang=\"ts\">`, so every prop carries a type"),
        );
        return None;
    }

    let script = script::read(path, text, &script_block, report)?;
    let mut parser = template::Parser::new(
        path,
        &text[template_block.span.range()],
        template_block.span.start,
        script.scope.clone(),
    );
    let body = parser.parse();
    report.extend(parser.diagnostics());
    let body = body?;

    let name = component_name(path);
    let mut component = Component {
        name,
        language: Language::known(Language::VUE),
        source: path.to_path_buf(),
        doc: script.doc,
        imports: script.imports,
        props: script.props,
        events: script.events,
        state: script.state,
        computed: script.computed,
        body,
        fixed_layout: script.fixed_layout,
    };
    // Each language says the same element's attributes in its own order. One order here is what
    // makes the same component read as the same IR whichever language it was written in.
    component.body.canonical();
    Some(component)
}

/// A component's name is its file name without the extension, so the generated Swift struct,
/// Kotlin function and Vue component are all findable from it.
pub fn component_name(path: &Path) -> String {
    path.file_name()
        .and_then(|name| name.to_str())
        // Everything from the first dot is extension: `Card.ui.swift` and an application's own
        // `Card.swift` both name a component called `Card`.
        .map(|name| name.split('.').next().unwrap_or(name).to_owned())
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use diag::Color;
    use ir::{Action, Node, Primitive, TokenKind, TokenRef, Value, Width, WidthClass};

    fn read_text(text: &str) -> (Option<Component>, Report) {
        let mut report = Report::new();
        let component = read(Path::new("weft/components/Card.ui.vue"), text, &mut report);
        (component, report)
    }

    fn rendered(report: &Report) -> String {
        report.render(Color::Never, false)
    }

    const CARD: &str = r#"
<script setup lang="ts">
import type { Post } from '@app/models'
const props = defineProps<{ post: Post; lines?: number }>()
const emit = defineEmits<{ like: []; open: [id: string] }>()
const expanded = ref(false)
</script>

<template>
  <VStack :spacing="space.md" :padding="space.lg" :background="color.surface">
    <HStack :spacing="space.sm">
      <Text :type="type.headline">{{ post.author.name }}</Text>
      <Spacer />
      <Text :type="type.footnote">{{ post.timestamp }}</Text>
    </HStack>
    <Text :line-limit="expanded ? undefined : 3">{{ post.body }}</Text>
    <Button a11y-label="Like this post" @tap="emit('like')">
      <Text>Like</Text>
    </Button>
  </VStack>
</template>
"#;

    #[test]
    fn reads_a_whole_component() {
        let (component, report) = read_text(CARD);
        let component = component.unwrap_or_else(|| panic!("{}", rendered(&report)));
        assert!(!report.has_errors(), "{}", rendered(&report));
        assert_eq!(component.name, "Card");
        assert_eq!(component.language.as_str(), "vue");
        assert_eq!(component.props.len(), 2);
        assert_eq!(component.events.len(), 2);
        assert_eq!(component.state.len(), 1);
        assert_eq!(component.body.element_count(), 8);
    }

    #[test]
    fn a_raw_html_tag_names_the_primitive_to_use() {
        let (component, report) = read_text(
            "<script setup lang=\"ts\"></script>\n<template><div><Text>hi</Text></div></template>",
        );
        assert!(component.is_none() || report.has_errors());
        let text = rendered(&report);
        assert!(text.contains("E0200"), "{text}");
        assert!(text.contains("`<div>` is not a Weft primitive"), "{text}");
    }

    #[test]
    fn a_style_block_is_refused_with_the_token_spelling() {
        let (_, report) = read_text(
            "<script setup lang=\"ts\"></script>\n<template><Text>hi</Text></template>\n\
             <style>.a { color: red }</style>",
        );
        let text = rendered(&report);
        assert!(text.contains("E0205"), "{text}");
        assert!(text.contains("color.surface"), "{text}");
    }

    #[test]
    fn a_component_with_no_script_says_so() {
        let (component, report) = read_text("<template><Text>hi</Text></template>");
        assert!(component.is_none());
        assert!(rendered(&report).contains("E0102"), "{}", rendered(&report));
    }

    #[test]
    fn a_component_with_no_template_says_so() {
        let (component, report) = read_text("<script setup lang=\"ts\"></script>");
        assert!(component.is_none());
        assert!(rendered(&report).contains("E0101"), "{}", rendered(&report));
    }

    #[test]
    fn a_duplicated_block_is_reported() {
        let (_, report) = read_text(
            "<script setup lang=\"ts\"></script><script setup lang=\"ts\"></script>\n\
             <template><Text>hi</Text></template>",
        );
        assert!(rendered(&report).contains("E0103"), "{}", rendered(&report));
    }

    #[test]
    fn an_unknown_directive_names_the_ones_that_exist() {
        let (_, report) = read_text(
            "<script setup lang=\"ts\"></script>\n\
             <template><Text v-html=\"x\">hi</Text></template>",
        );
        let text = rendered(&report);
        assert!(text.contains("E0202"), "{text}");
    }

    #[test]
    fn reads_tokens_handlers_and_accessibility() {
        let (component, report) = read_text(CARD);
        let component = component.unwrap_or_else(|| panic!("{}", rendered(&report)));
        let Node::Element { element } = &component.body else {
            panic!("no root")
        };
        assert_eq!(
            element
                .attribute("spacing")
                .and_then(|a| a.value.base())
                .and_then(Value::token),
            Some(&TokenRef::new(TokenKind::Dimension, "md"))
        );
        assert_eq!(
            element
                .attribute("background")
                .and_then(|a| a.value.base())
                .and_then(Value::token),
            Some(&TokenRef::new(TokenKind::Color, "surface"))
        );
        let mut buttons = Vec::new();
        component.body.visit(&mut |node| {
            if let Node::Element { element } = node
                && element.kind.primitive() == Some(Primitive::Button)
            {
                buttons.push(element.clone());
            }
        });
        assert_eq!(buttons.len(), 1);
        let button = &buttons[0];
        assert!(button.a11y.label.is_some());
        match &button.handler("tap").expect("no tap handler").action {
            Action::Emit { event, args } => {
                assert_eq!(event, "like");
                assert_eq!(args.as_slice(), []);
            }
            other => panic!("the handler is {other:?}"),
        }
    }

    #[test]
    fn reads_a_conditional_chain() {
        let (component, report) = read_text(
            "<script setup lang=\"ts\">\nconst props = defineProps<{ count: number }>()\n</script>\n\
             <template>\n  <VStack>\n    <Text v-if=\"count == 0\">None</Text>\n\
             <Text v-else-if=\"count == 1\">One</Text>\n    <Text v-else>Many</Text>\n\
             </VStack>\n</template>",
        );
        let component = component.unwrap_or_else(|| panic!("{}", rendered(&report)));
        assert!(!report.has_errors(), "{}", rendered(&report));
        let Node::Element { element } = &component.body else {
            panic!("no root")
        };
        assert_eq!(element.children.len(), 1);
        match &element.children[0] {
            Node::Conditional {
                branches, fallback, ..
            } => {
                assert_eq!(branches.len(), 2);
                assert!(fallback.is_some());
                assert_eq!(branches[0].condition.to_string(), "count == 0");
            }
            other => panic!("the child is {other:?}"),
        }
    }

    #[test]
    fn reads_a_loop_with_an_index_and_a_key() {
        let (component, report) = read_text(
            "<script setup lang=\"ts\">\nconst props = defineProps<{ names: string[] }>()\n</script>\n\
             <template><List><Text v-for=\"(name, i) in names\" :key=\"name\">{{ name }}</Text></List></template>",
        );
        let component = component.unwrap_or_else(|| panic!("{}", rendered(&report)));
        assert!(!report.has_errors(), "{}", rendered(&report));
        let Node::Element { element } = &component.body else {
            panic!("no root")
        };
        match &element.children[0] {
            Node::Each {
                item, index, list, ..
            } => {
                assert_eq!(item, "name");
                assert_eq!(index.as_deref(), Some("i"));
                assert_eq!(list.to_string(), "names");
            }
            other => panic!("the child is {other:?}"),
        }
    }

    #[test]
    fn reads_a_value_per_width_class() {
        let (component, report) = read_text(
            "<script setup lang=\"ts\"></script>\n\
             <template><VStack :columns=\"{ compact: 1, medium: 2, expanded: 3 }\"><Text>hi</Text></VStack></template>",
        );
        let component = component.unwrap_or_else(|| panic!("{}", rendered(&report)));
        assert!(!report.has_errors(), "{}", rendered(&report));
        let Node::Element { element } = &component.body else {
            panic!("no root")
        };
        let columns = element.attribute("columns").expect("no columns");
        assert!(!columns.is_uniform());
        assert_eq!(
            columns
                .at(WidthClass::XLarge)
                .and_then(Value::expr)
                .map(ToString::to_string),
            Some("3".to_owned())
        );
        assert!(component.is_responsive());
    }

    #[test]
    fn reads_an_adaptive_structure() {
        let (component, report) = read_text(
            "<script setup lang=\"ts\"></script>\n\
             <template><Adaptive>\n  <template #compact><Text>phone</Text></template>\n\
             <template #expanded><HStack><Text>desk</Text></HStack></template>\n\
             </Adaptive></template>",
        );
        let component = component.unwrap_or_else(|| panic!("{}", rendered(&report)));
        assert!(!report.has_errors(), "{}", rendered(&report));
        match &component.body {
            Node::Adaptive {
                arms, by_window, ..
            } => {
                assert!(!by_window);
                assert_eq!(arms.classes().count(), 2);
                assert!(arms.at(WidthClass::Large).is_some());
            }
            other => panic!("the root is {other:?}"),
        }
    }

    #[test]
    fn a_toggle_handler_reads_as_a_toggle() {
        let (component, report) = read_text(
            "<script setup lang=\"ts\">\nconst expanded = ref(false)\n</script>\n\
             <template><Button a11y-label=\"More\" @tap=\"expanded = !expanded\"><Text>More</Text></Button></template>",
        );
        let component = component.unwrap_or_else(|| panic!("{}", rendered(&report)));
        assert!(!report.has_errors(), "{}", rendered(&report));
        let Node::Element { element } = &component.body else {
            panic!("no root")
        };
        match &element.handler("tap").expect("no handler").action {
            Action::ToggleState { name } => assert_eq!(name, "expanded"),
            other => panic!("the action is {other:?}"),
        }
    }

    #[test]
    fn an_expression_outside_the_subset_names_the_alternative() {
        let (_, report) = read_text(
            "<script setup lang=\"ts\">\nconst props = defineProps<{ body: string }>()\n</script>\n\
             <template><Text>{{ body.split(',')[0] }}</Text></template>",
        );
        let text = rendered(&report);
        assert!(text.contains("E0203"), "{text}");
        assert!(text.contains("native view model"), "{text}");
    }

    #[test]
    fn a_computed_value_is_lowered_like_any_expression() {
        let (component, report) = read_text(
            "<script setup lang=\"ts\">\nconst props = defineProps<{ first: string; last: string }>()\n\
             const whole = computed(() => props.first + ' ' + props.last)\n</script>\n\
             <template><Text>{{ whole }}</Text></template>",
        );
        let component = component.unwrap_or_else(|| panic!("{}", rendered(&report)));
        assert!(!report.has_errors(), "{}", rendered(&report));
        assert_eq!(component.computed.len(), 1);
        assert_eq!(component.computed[0].expr.to_string(), "first + ' ' + last");
    }

    #[test]
    fn a_union_of_names_becomes_an_enum() {
        let (component, report) = read_text(
            "<script setup lang=\"ts\">\nconst props = defineProps<{ size: 'small' | 'large' }>()\n</script>\n\
             <template><Text>{{ size }}</Text></template>",
        );
        let component = component.unwrap_or_else(|| panic!("{}", rendered(&report)));
        assert_eq!(component.props[0].ty.written(), "'small' | 'large'");
    }

    #[test]
    fn a_fixed_width_above_compact_is_still_read_and_left_to_the_check_pass() {
        let (component, report) = read_text(
            "<script setup lang=\"ts\"></script>\n\
             <template><VStack width=\"fixed(480)\"><Text>hi</Text></VStack></template>",
        );
        let component = component.unwrap_or_else(|| panic!("{}", rendered(&report)));
        let Node::Element { element } = &component.body else {
            panic!("no root")
        };
        assert_eq!(
            element.attribute("width").and_then(|a| a.value.base()),
            Some(&Value::Width {
                width: Width::Fixed { value: 480.0 }
            })
        );
    }

    #[test]
    fn a_lone_string_value_is_text_and_not_a_directive() {
        let (component, report) = read_text(
            "<script setup lang=\"ts\"></script>\n\
             <template><Image :a11y-label=\"'A cat'\" /></template>",
        );
        let component = component.unwrap_or_else(|| panic!("{}", rendered(&report)));
        assert!(!report.has_errors(), "{}", rendered(&report));
        let Node::Element { element } = &component.body else {
            panic!("no root")
        };
        assert_eq!(
            element
                .a11y
                .label
                .as_ref()
                .and_then(Value::expr)
                .map(ToString::to_string),
            Some("'A cat'".to_owned())
        );
    }

    #[test]
    fn a_script_that_is_not_typescript_is_refused() {
        let (component, report) =
            read_text("<script setup>\n</script>\n<template><Text>hi</Text></template>");
        assert!(component.is_none());
        assert!(
            rendered(&report).contains("a Weft script is TypeScript"),
            "{}",
            rendered(&report)
        );
    }

    #[test]
    fn the_root_is_the_one_element_a_template_holds() {
        let (component, report) = read_text(
            "<script setup lang=\"ts\"></script>\n<template><VStack><Text>hi</Text></VStack></template>",
        );
        let component = component.unwrap_or_else(|| panic!("{}", rendered(&report)));
        match &component.body {
            Node::Element { element } => {
                assert_eq!(element.kind.primitive(), Some(Primitive::VStack));
                assert_eq!(element.children.len(), 1);
            }
            other => panic!("the root is {other:?}"),
        }
    }
}
