//! The Vue emitter, end to end: a Vue component in, a Vue component out.

use std::path::Path;

use diag::{Color, Report};
use emit_vue::Vue;
use plugin::{Context, Emitter, SupportContext};
use tokens::{Layer, TokenSet};

const TOKENS: &str = r##"{
  "color": { "$type": "color", "surface": { "$value": "#ffffff" },
             "ink": { "$value": "#1c1c1e" } },
  "space": { "$type": "dimension", "sm": { "$value": "8px" }, "md": { "$value": "12px" } },
  "type": { "$type": "typography", "body": { "$value": { "fontSize": "17px" } } }
}"##;

const DARK: &str = r##"{
  "color": { "$type": "color", "surface": { "$value": "#000000" },
             "ink": { "$value": "#f2f2f7" } }
}"##;

const ADAPTERS: &str = "[Avatar]\nkind = \"brand\"\nweb = \"GAvatar\"\n";

fn tokens() -> TokenSet {
    let mut set = TokenSet::new();
    let mut problems = Vec::new();
    set.absorb(&Layer::base("weft/tokens.json"), TOKENS, &mut problems);
    set.absorb(
        &Layer {
            file: "weft/tokens.dark.json".into(),
            theme: ir::Theme::Dark,
            width: None,
        },
        DARK,
        &mut problems,
    );
    assert!(problems.is_empty(), "{problems:?}");
    set
}

fn adapters() -> pass::Adapters {
    let mut adapters = pass::Adapters::new();
    let problems = adapters.absorb(
        Path::new("weft/adapters/app.toml"),
        ADAPTERS,
        &[ir::Target::known(ir::Target::WEB)],
    );
    assert!(problems.is_empty(), "{problems:?}");
    adapters
}

fn emit(source: &str) -> String {
    emit_with(source, &config::Config::default())
}

/// Read a component through the Vue reader, run every pass, and emit Vue with this configuration.
fn emit_with(source: &str, config: &config::Config) -> String {
    let mut report = Report::new();
    let path = Path::new("weft/components/Card.ui.vue");
    let mut component = read_vue::read(path, source, &mut report)
        .unwrap_or_else(|| panic!("{}", report.render(Color::Never, false)));
    let tokens = tokens();
    let adapters = adapters();
    assert!(
        pass::run(&mut component, &adapters, &tokens, &[], &mut report),
        "{}",
        report.render(Color::Never, false)
    );

    let context = Context {
        component: &component,
        config,
        tokens: &tokens,
        adapters: &adapters,
        siblings: &[],
        weft_version: "0.0.0",
    };
    let files = Vue::html()
        .emit(&context)
        .expect("the emitter reported a problem");
    assert_eq!(files.len(), 1);
    assert_eq!(files[0].path, Path::new("Card.vue"));
    files[0].text.clone()
}

fn support() -> Vec<plugin::Generated> {
    let config = config::Config::default();
    let tokens = tokens();
    let adapters = adapters();
    let context = SupportContext {
        config: &config,
        tokens: &tokens,
        adapters: &adapters,
        capabilities: &pass::Capabilities::new(),
        components: &[],
        weft_version: "0.0.0",
    };
    Vue::html()
        .emit_support(&context)
        .expect("the emitter reported a problem")
}

const CARD: &str = r#"
<script setup lang="ts">
const props = defineProps<{ title: string; count: number }>()
const emit = defineEmits<{ open: [id: string] }>()
const expanded = ref(false)
</script>

<template>
  <VStack :spacing="space.md" :background="color.surface">
    <Text :type="type.body" :foreground="color.ink">{{ title }}</Text>
    <Button a11y-label="Open" @tap="emit('open', title)"><Text>Open</Text></Button>
  </VStack>
</template>
"#;

#[test]
fn writes_a_single_file_component_with_a_typed_script() {
    let vue = emit(CARD);
    assert!(vue.contains("<script setup lang=\"ts\">"), "{vue}");
    assert!(vue.contains("const props = defineProps<{"), "{vue}");
    assert!(vue.contains("title: string"), "{vue}");
    assert!(vue.contains("count: number"), "{vue}");
    assert!(vue.contains("open: [id: string]"), "{vue}");
    assert!(vue.contains("const expanded = ref(false)"), "{vue}");
}

#[test]
fn nothing_framework_specific_is_imported() {
    let vue = emit(CARD);
    assert!(!vue.contains("vue-router"), "{vue}");
    assert!(!vue.contains("pinia"), "{vue}");
    assert!(!vue.contains("createApp"), "{vue}");
    assert!(!vue.contains("#app"), "{vue}");
}

#[test]
fn primitives_become_real_elements_with_one_class_each() {
    let vue = emit(CARD);
    // The outermost element carries the component's own name beside its primitive's class, so a
    // stylesheet or a walk can hold this one component.
    // An element with enough attributes to overrun the line gives each of them a line, so the class
    // is asserted on its own rather than beside the tag it opens.
    assert!(vue.contains("class=\"weft-card weft-vstack\""), "{vue}");
    assert!(vue.contains("<span class=\"weft-text\""), "{vue}");
    assert!(vue.contains("class=\"weft-button\""), "{vue}");
    assert!(vue.contains("type=\"button\""), "{vue}");
}

#[test]
fn a_handler_is_written_without_escaping_its_quotes() {
    let vue = emit(CARD);
    assert!(
        vue.contains("@click=\"emit('open', props.title)\""),
        "{vue}"
    );
    assert!(!vue.contains("&quot;"), "{vue}");
}

#[test]
fn tokens_are_read_as_custom_properties_in_one_style_object() {
    let vue = emit(CARD);
    assert!(vue.contains("'gap': 'var(--weft-space-md)'"), "{vue}");
    assert!(
        vue.contains("'background': 'var(--weft-color-surface)'"),
        "{vue}"
    );
    assert!(vue.contains("'font': 'var(--weft-type-body)'"), "{vue}");
    // One style attribute per element, never two.
    for line in vue.lines() {
        assert!(
            line.matches(":style=").count() <= 1,
            "two style attributes: {line}"
        );
    }
}

#[test]
fn a_control_carries_its_accessible_name() {
    assert!(
        emit(CARD).contains("aria-label=\"Open\""),
        "no accessible name"
    );
}

#[test]
fn a_value_per_class_is_picked_in_the_template() {
    let vue = emit(
        "<script setup lang=\"ts\">\nconst props = defineProps<{ body: string }>()\n</script>\n\
         <template><Text :line-limit=\"{ compact: 1, expanded: 3 }\">{{ body }}</Text></template>",
    );
    assert!(
        vue.contains("import { useWeftWidth, weftPick } from './weft-width'"),
        "{vue}"
    );
    assert!(vue.contains("const weftWidth = useWeftWidth()"), "{vue}");
    assert!(
        vue.contains("weftPick({ compact: 1, expanded: 3 }, weftWidth)"),
        "{vue}"
    );
}

#[test]
fn a_loop_keeps_its_key() {
    let vue = emit(
        "<script setup lang=\"ts\">\nconst props = defineProps<{ posts: string[] }>()\n\
         defineOptions({ fixedLayout: true })\n</script>\n\
         <template><List><Text v-for=\"post in posts\" :key=\"post\">{{ post }}</Text></List></template>",
    );
    assert!(vue.contains("v-for=\"post in props.posts\""), "{vue}");
    assert!(vue.contains(":key=\"post\""), "{vue}");
}

#[test]
fn a_registered_component_is_written_as_what_it_becomes_on_the_web() {
    let vue = emit(
        "<script setup lang=\"ts\">\nconst props = defineProps<{ url: string }>()\n</script>\n\
         <template><Avatar :url=\"url\" size=\"small\" /></template>",
    );
    assert!(
        vue.contains("<GAvatar class=\"weft-card\" :url=\"props.url\" size=\"small\" />"),
        "{vue}"
    );
}

#[test]
fn the_support_files_carry_the_tokens_the_styles_and_the_width() {
    let files = support();
    let names: Vec<String> = files.iter().map(|f| f.path.display().to_string()).collect();
    assert_eq!(names, vec!["weft-tokens.css", "weft.css", "weft-width.ts"]);

    let tokens = &files[0].text;
    assert!(
        tokens.contains("--weft-color-surface: #ffffff;"),
        "{tokens}"
    );
    assert!(
        tokens.contains("@media (prefers-color-scheme: dark)"),
        "{tokens}"
    );
    assert!(tokens.contains("[data-weft-theme='dark']"), "{tokens}");
    assert!(tokens.contains("--weft-space-md: 12px;"), "{tokens}");

    let sheet = &files[1].text;
    // A stack sizes itself to what it holds. Size containment on every stack made a row that had
    // to shrink to fit measure as empty, so it collapsed to its own padding.
    assert!(!sheet.contains("container-type"), "{sheet}");
    // A control answers over the whole of its own box, which a browser does without being asked,
    // and is drawn at the size the design gave it rather than at a minimum written here.
    assert!(!sheet.contains("min-height: 48px;"), "{sheet}");
    assert!(sheet.contains("prefers-reduced-motion"), "{sheet}");

    let width = &files[2].text;
    assert!(width.contains("export function useWeftWidth()"), "{width}");
    assert!(width.contains("ResizeObserver"), "{width}");
    assert!(width.contains("compact: 0,"), "{width}");
    assert!(width.contains("xlarge: 1600,"), "{width}");
}

#[test]
fn every_colour_is_written_for_both_appearances() {
    let files = support();
    let tokens = &files[0].text;
    assert!(
        tokens.contains("--weft-color-surface: #ffffff;"),
        "{tokens}"
    );
    assert!(
        tokens.contains("--weft-color-surface: #000000;"),
        "{tokens}"
    );
}

const SHELL: &str = r#"
<script setup lang="ts">
const props = defineProps<{ title: string }>()
</script>

<template>
  <Adaptive by-window>
    <template #compact>
      <Text :type="type.body" :foreground="color.ink">{{ title }}</Text>
    </template>
    <template #expanded>
      <VStack :spacing="space.md">
        <Text :type="type.body" :foreground="color.ink">{{ title }}</Text>
      </VStack>
    </template>
  </Adaptive>
</template>
"#;

#[test]
fn every_width_class_is_covered_by_an_arm() {
    let vue = emit(SHELL);
    // A class with no arm of its own draws the next smaller one, so each arm covers a group.
    assert!(
        vue.contains("v-if=\"weftWindowWidth === 'compact' || weftWindowWidth === 'medium'\""),
        "{vue}"
    );
    assert!(
        vue.contains(
            "v-if=\"weftWindowWidth === 'expanded' || weftWindowWidth === 'large' \
             || weftWindowWidth === 'xlarge'\""
        ),
        "{vue}"
    );
    // A class is written in single quotes, because the attribute around it uses double ones.
    assert!(!vue.contains("&quot;"), "{vue}");
}

#[test]
fn a_switch_on_the_window_reads_the_window() {
    let vue = emit(SHELL);
    assert!(
        vue.contains("import { useWeftWindowWidth } from './weft-width'"),
        "{vue}"
    );
    assert!(
        vue.contains("const weftWindowWidth = useWeftWindowWidth()"),
        "{vue}"
    );
}

#[test]
fn a_model_comes_from_the_module_the_project_names() {
    let source = r#"
<script setup lang="ts">
import type { Post } from './wherever'

const props = defineProps<{ post: Post }>()
</script>

<template>
  <Text :type="type.body" :foreground="color.ink">{{ post.title }}</Text>
</template>
"#;
    // Without a configured module, the component's own import is what it says.
    assert!(
        emit(source).contains("import type { Post } from './wherever'"),
        "{}",
        emit(source)
    );

    let mut config = config::Config::default();
    config
        .models
        .set(ir::Target::known(ir::Target::WEB), "@app/models");
    let written = emit_with(source, &config);
    assert!(
        written.contains("import type { Post } from '@app/models'"),
        "{written}"
    );
}

#[test]
fn a_component_from_the_project_is_imported_by_file() {
    let source = r#"
<script setup lang="ts">
const props = defineProps<{ title: string }>()
const emit = defineEmits<{ picked: [] }>()
</script>

<template>
  <VStack :spacing="space.md">
    <Greeting :name="title" @greet="emit('picked')" />
  </VStack>
</template>
"#;
    let mut report = Report::new();
    let path = Path::new("weft/components/Card.ui.vue");
    let mut component = read_vue::read(path, source, &mut report)
        .unwrap_or_else(|| panic!("{}", report.render(Color::Never, false)));
    let tokens = tokens();
    let adapters = adapters();
    let greeting = sibling();
    let siblings = std::slice::from_ref(&greeting);
    assert!(
        pass::run(&mut component, &adapters, &tokens, siblings, &mut report),
        "{}",
        report.render(Color::Never, false)
    );

    let config = config::Config::default();
    let context = Context {
        component: &component,
        config: &config,
        tokens: &tokens,
        adapters: &adapters,
        siblings,
        weft_version: "0.0.0",
    };
    let files = Vue::html()
        .emit(&context)
        .expect("the emitter reported a problem");
    let written = &files[0].text;
    assert!(
        written.contains("import Greeting from './Greeting.vue'"),
        "{written}"
    );
    // The event it declares is listened for by name.
    assert!(written.contains("@greet=\"emit('picked')\""), "{written}");
}

/// A component called `Greeting` taking one prop and reporting one event, for a use to be held to.
fn sibling() -> ir::Component {
    let mut report = Report::new();
    let path = Path::new("weft/components/Greeting.ui.vue");
    let source = r#"
<script setup lang="ts">
const props = defineProps<{ name: string }>()
const emit = defineEmits<{ greet: [] }>()
</script>

<template>
  <Text :type="type.body" :foreground="color.ink">{{ name }}</Text>
</template>
"#;
    read_vue::read(path, source, &mut report)
        .unwrap_or_else(|| panic!("{}", report.render(Color::Never, false)))
}

/// A project whose screens are drawn with its own primitive components, not the framework's
/// elements: the same component, written in the project's own words, under its own target.
///
/// This is what lets one definition serve a framework and a runtime that has no elements at all.
#[test]
fn a_project_vocabulary_is_written_in_the_projects_own_components() {
    let mut report = Report::new();
    let path = Path::new("weft/components/Card.ui.vue");
    let mut component = read_vue::read(path, SAID, &mut report)
        .unwrap_or_else(|| panic!("{}", report.render(Color::Never, false)));
    let tokens = tokens();
    let adapters = adapters();
    let config = config::Config::default();
    assert!(
        pass::run(&mut component, &adapters, &tokens, &[], &mut report),
        "{}",
        report.render(Color::Never, false)
    );
    let context = Context {
        component: &component,
        config: &config,
        tokens: &tokens,
        adapters: &adapters,
        siblings: &[],
        weft_version: "0.0.0",
    };
    let mut words = std::collections::BTreeMap::new();
    words.insert("box".to_owned(), "Box".to_owned());
    words.insert("text".to_owned(), "Label".to_owned());
    let emitter = Vue::speaking(emit_vue::Words {
        target: "room".parse().expect("a target identifier"),
        from: "../ui/platform/index.js".to_owned(),
        words,
    });
    let files = emitter
        .emit(&context)
        .expect("the emitter reported a problem");
    let out = &files[0].text;

    assert!(
        out.contains("import { Box, Label } from '../ui/platform/index.js'"),
        "the file imports the words it draws with, and only those:\n{out}"
    );
    assert!(
        out.contains("<Box class=\"weft-card weft-hstack\""),
        "{out}"
    );
    assert!(out.contains("</Box>"), "{out}");
    assert!(out.contains("<Label class=\"weft-text\""), "{out}");
    assert!(
        !out.contains("<div") && !out.contains("<span"),
        "nothing is drawn with an element the project does not use:\n{out}"
    );
    assert!(
        out.contains("for room"),
        "the header names the target it was written for:\n{out}"
    );
}

const SAID: &str = r#"<script setup lang="ts">
const props = defineProps<{ who: string; said: string }>()
</script>

<template>
  <HStack :spacing="space.sm">
    <Text :foreground="color.ink">{{ who }}</Text>
  </HStack>
</template>
"#;
