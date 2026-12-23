//! The passes between a reader and an emitter.
//!
//! **Check** enforces the subset, resolves every name, and holds a component to the
//! accessibility and width rules. **Resolve** applies tokens and adapters. Together they are
//! what makes the three readers interchangeable: whatever language a component was written in,
//! it leaves here as the same checked IR.

mod adapter;
mod check;
mod resolve;

use diag::Report;
use ir::Component;

pub use adapter::{Adapter, Adapters, Kind};
pub use check::check;
pub use resolve::resolve;

/// Run every pass over `component`, annotating it in place.
///
/// `siblings` names every other component the project holds, because a component may use one.
///
/// Returns `true` when the component is ready for an emitter, which is to say nothing stopped it.
pub fn run(
    component: &mut Component,
    adapters: &Adapters,
    tokens: &tokens::TokenSet,
    siblings: &[String],
    report: &mut Report,
) -> bool {
    let before = report.error_count();
    report.extend(check::check(component, adapters, siblings));
    report.extend(check::check_events(component));
    report.extend(check::check_state_writes(component));
    report.extend(resolve::resolve(component, tokens));
    report.error_count() == before
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use diag::{Color, Report};
    use ir::Component;
    use tokens::{Layer, TokenSet};

    use super::*;

    const TOKENS: &str = r##"{
      "color": { "$type": "color", "surface": { "$value": "#ffffff" } },
      "space": { "$type": "dimension", "md": { "$value": "12px" } },
      "type": { "$type": "typography", "body": { "$value": { "fontSize": "17px" } } }
    }"##;

    const ADAPTERS: &str = "[Avatar]\nkind = \"brand\"\nios = \"GossAvatar\"\n\
                            android = \"GossAvatar\"\nweb = \"GAvatar\"\n";

    fn tokens() -> TokenSet {
        let mut set = TokenSet::new();
        let mut diagnostics = Vec::new();
        set.absorb(&Layer::base("weft/tokens.json"), TOKENS, &mut diagnostics);
        assert!(diagnostics.is_empty(), "{diagnostics:?}");
        set
    }

    fn adapters() -> Adapters {
        let mut adapters = Adapters::new();
        let diagnostics = adapters.absorb(
            Path::new("weft/adapters/goss.toml"),
            ADAPTERS,
            &ir::Target::builtin(),
        );
        assert!(diagnostics.is_empty(), "{diagnostics:?}");
        adapters
    }

    /// Read a component through the Vue reader, so the passes are tested on real IR.
    fn component(text: &str) -> (Option<Component>, Report) {
        let mut report = Report::new();
        let path = Path::new("weft/components/Card.ui.vue");
        let component = read_vue::read(path, text, &mut report);
        (component, report)
    }

    fn run_all(text: &str) -> (Option<Component>, Report) {
        let (component, mut report) = component(text);
        let Some(mut component) = component else {
            return (None, report);
        };
        assert_eq!(component.language.as_str(), "vue");
        run(&mut component, &adapters(), &tokens(), &[], &mut report);
        (Some(component), report)
    }

    fn rendered(report: &Report) -> String {
        report.render(Color::Never, false)
    }

    const GOOD: &str = r#"
<script setup lang="ts">
const props = defineProps<{ title: string; count: number }>()
const emit = defineEmits<{ open: [] }>()
const expanded = ref(false)
</script>

<template>
  <VStack :spacing="space.md" :background="color.surface">
    <Text :type="type.body">{{ title }}</Text>
    <Button a11y-label="Open" @tap="emit('open')"><Text>Open {{ count }}</Text></Button>
  </VStack>
</template>
"#;

    #[test]
    fn a_whole_component_passes_every_rule() {
        let (component, report) = run_all(GOOD);
        let component = component.unwrap_or_else(|| panic!("{}", rendered(&report)));
        assert!(!report.has_errors(), "{}", rendered(&report));
        let mut unresolved = false;
        component.body.visit_exprs(&mut |expr| {
            if expr.has_unresolved() {
                unresolved = true;
            }
        });
        assert!(!unresolved, "a reference was left unresolved");
    }

    #[test]
    fn a_name_nothing_declares_is_named_with_the_closest_one() {
        let (_, report) = run_all(
            "<script setup lang=\"ts\">\nconst props = defineProps<{ title: string }>()\n</script>\n\
             <template><Text>{{ titel }}</Text></template>",
        );
        let text = rendered(&report);
        assert!(text.contains("E0301"), "{text}");
        assert!(text.contains("did you mean `title`?"), "{text}");
    }

    #[test]
    fn a_loop_binding_resolves_inside_its_own_body_only() {
        let (component, report) = run_all(
            "<script setup lang=\"ts\">\nconst props = defineProps<{ posts: string[] }>()\n</script>\n\
             <template><List><Text v-for=\"post in posts\" :key=\"post\">{{ post }}</Text></List></template>",
        );
        assert!(component.is_some(), "{}", rendered(&report));
        assert!(!report.has_errors(), "{}", rendered(&report));
    }

    #[test]
    fn a_loop_binding_does_not_leak_outside_its_body() {
        let (_, report) = run_all(
            "<script setup lang=\"ts\">\nconst props = defineProps<{ posts: string[] }>()\n</script>\n\
             <template><VStack><List><Text v-for=\"post in posts\" :key=\"post\">{{ post }}</Text></List>\
             <Text>{{ post }}</Text></VStack></template>",
        );
        assert!(rendered(&report).contains("E0301"), "{}", rendered(&report));
    }

    #[test]
    fn an_unknown_token_is_reported_against_the_attribute() {
        let (_, report) = run_all(
            "<script setup lang=\"ts\"></script>\n\
             <template><VStack :spacing=\"space.enormous\"><Text>hi</Text></VStack></template>",
        );
        let text = rendered(&report);
        assert!(text.contains("E0400"), "{text}");
        assert!(text.contains("the `space` tokens are `md`"), "{text}");
    }

    #[test]
    fn a_colour_on_a_spacing_property_is_refused() {
        let (_, report) = run_all(
            "<script setup lang=\"ts\"></script>\n\
             <template><VStack :spacing=\"color.surface\"><Text>hi</Text></VStack></template>",
        );
        assert!(rendered(&report).contains("E0401"), "{}", rendered(&report));
    }

    #[test]
    fn a_control_with_nothing_to_announce_is_refused() {
        let (_, report) = run_all(
            "<script setup lang=\"ts\">\nconst emit = defineEmits<{ open: [] }>()\n</script>\n\
             <template><Button @tap=\"emit('open')\"><Image a11y-hidden /></Button></template>",
        );
        assert!(rendered(&report).contains("E0600"), "{}", rendered(&report));
    }

    #[test]
    fn an_image_is_described_or_marked_decorative() {
        let (_, report) =
            run_all("<script setup lang=\"ts\"></script>\n<template><Image /></template>");
        assert!(rendered(&report).contains("E0602"), "{}", rendered(&report));
    }

    #[test]
    fn text_outside_a_text_element_is_refused() {
        let (_, report) = run_all(
            "<script setup lang=\"ts\"></script>\n<template><VStack>loose words</VStack></template>",
        );
        let text = rendered(&report);
        assert!(text.contains("E0206"), "{text}");
        assert!(text.contains("wrap it in `<Text>`"), "{text}");
    }

    #[test]
    fn children_on_a_leaf_are_refused() {
        let (_, report) = run_all(
            "<script setup lang=\"ts\"></script>\n\
             <template><Image a11y-label=\"A cat\"><Text>hi</Text></Image></template>",
        );
        assert!(rendered(&report).contains("E0207"), "{}", rendered(&report));
    }

    #[test]
    fn a_fixed_width_above_a_phone_is_refused() {
        let (_, report) = run_all(
            "<script setup lang=\"ts\"></script>\n\
             <template><VStack width=\"fixed(480)\"><Text>hi</Text></VStack></template>",
        );
        let text = rendered(&report);
        assert!(text.contains("E0500"), "{text}");
        assert!(text.contains("max(600)"), "{text}");
    }

    #[test]
    fn a_fixed_width_inside_a_phone_is_allowed() {
        let (_, report) = run_all(
            "<script setup lang=\"ts\"></script>\n\
             <template><VStack width=\"fixed(44)\"><Text>hi</Text></VStack></template>",
        );
        assert!(!report.has_errors(), "{}", rendered(&report));
    }

    #[test]
    fn an_unregistered_component_names_the_adapter_directory() {
        let (_, report) =
            run_all("<script setup lang=\"ts\"></script>\n<template><Carousel /></template>");
        let text = rendered(&report);
        assert!(text.contains("E0201"), "{text}");
        assert!(text.contains("weft/adapters"), "{text}");
    }

    #[test]
    fn a_registered_component_passes() {
        let (component, report) = run_all(
            "<script setup lang=\"ts\">\nconst props = defineProps<{ url: string }>()\n</script>\n\
             <template><Avatar :url=\"url\" size=\"small\" /></template>",
        );
        assert!(component.is_some(), "{}", rendered(&report));
        assert!(!report.has_errors(), "{}", rendered(&report));
    }

    #[test]
    fn an_undeclared_event_names_the_declaration_to_add() {
        let (_, report) = run_all(
            "<script setup lang=\"ts\"></script>\n\
             <template><Button a11y-label=\"Like\" @tap=\"emit('like')\"><Text>Like</Text></Button></template>",
        );
        let text = rendered(&report);
        assert!(text.contains("E0302"), "{text}");
        assert!(text.contains("defineEmits"), "{text}");
    }

    #[test]
    fn an_event_given_the_wrong_number_of_values_is_refused() {
        let (_, report) = run_all(
            "<script setup lang=\"ts\">\nconst props = defineProps<{ id: string }>()\n\
             const emit = defineEmits<{ open: [id: string] }>()\n</script>\n\
             <template><Button a11y-label=\"Open\" @tap=\"emit('open')\"><Text>Open</Text></Button></template>",
        );
        assert!(
            rendered(&report).contains("carries 1 value"),
            "{}",
            rendered(&report)
        );
    }

    #[test]
    fn a_phone_only_collection_is_warned_about_without_stopping_the_build() {
        let (component, report) = run_all(
            "<script setup lang=\"ts\">\nconst props = defineProps<{ posts: string[] }>()\n</script>\n\
             <template><List><Text v-for=\"post in posts\" :key=\"post\">{{ post }}</Text></List></template>",
        );
        assert!(component.is_some());
        assert!(!report.has_errors(), "{}", rendered(&report));
        assert!(rendered(&report).contains("E0503"), "{}", rendered(&report));
    }

    #[test]
    fn confirming_a_fixed_layout_silences_the_warning() {
        let (_, report) = run_all(
            "<script setup lang=\"ts\">\nconst props = defineProps<{ posts: string[] }>()\n\
             defineOptions({ fixedLayout: true })\n</script>\n\
             <template><List><Text v-for=\"post in posts\" :key=\"post\">{{ post }}</Text></List></template>",
        );
        assert!(
            !rendered(&report).contains("E0503"),
            "{}",
            rendered(&report)
        );
    }

    #[test]
    fn a_loop_without_a_key_of_its_own_is_warned_about() {
        let (_, report) = run_all(
            "<script setup lang=\"ts\">\nconst props = defineProps<{ posts: string[] }>()\n\
             defineOptions({ fixedLayout: true })\n</script>\n\
             <template><List><Text v-for=\"post in posts\">{{ post }}</Text></List></template>",
        );
        assert!(
            rendered(&report).contains("no key of its own"),
            "{}",
            rendered(&report)
        );
    }

    const USING: &str = r#"
<script setup lang="ts">
const props = defineProps<{ title: string }>()
</script>

<template>
  <VStack :spacing="space.md">
    <Greeting :name="title" />
  </VStack>
</template>
"#;

    #[test]
    fn a_component_may_use_another_component_in_the_project() {
        // Nothing declares it when the project holds nothing else.
        let (read, mut report) = component(USING);
        let mut alone = read.expect("a component");
        assert!(!run(&mut alone, &adapters(), &tokens(), &[], &mut report));
        assert!(
            rendered(&report).contains("nothing declares a component called `Greeting`"),
            "{}",
            rendered(&report)
        );

        // A sibling of that name is what it is.
        let (read, mut report) = component(USING);
        let mut using = read.expect("a component");
        let siblings = vec!["Greeting".to_owned()];
        assert!(
            run(&mut using, &adapters(), &tokens(), &siblings, &mut report),
            "{}",
            rendered(&report)
        );
    }
}
