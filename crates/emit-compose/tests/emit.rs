//! The Compose emitter, end to end: a Vue component in, Kotlin out.

use std::path::Path;

use diag::{Color, Report};
use emit_compose::Compose;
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

const WIDE: &str = r#"{ "space": { "$type": "dimension", "md": { "$value": "20px" } } }"#;

const ADAPTERS: &str = "[Avatar]\nkind = \"brand\"\nandroid = \"GossAvatar\"\n";

fn tokens(wide: bool) -> TokenSet {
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
    if wide {
        set.absorb(
            &Layer {
                file: "weft/tokens.expanded.json".into(),
                theme: ir::Theme::Light,
                width: Some(ir::WidthClass::Expanded),
            },
            WIDE,
            &mut problems,
        );
    }
    assert!(problems.is_empty(), "{problems:?}");
    set
}

fn adapters() -> pass::Adapters {
    let mut adapters = pass::Adapters::new();
    let problems = adapters.absorb(
        Path::new("weft/adapters/app.toml"),
        ADAPTERS,
        &[ir::Target::known(ir::Target::ANDROID)],
    );
    assert!(problems.is_empty(), "{problems:?}");
    adapters
}

fn emit(source: &str, wide: bool) -> String {
    emit_with(source, wide, &config::Config::default())
}

/// The same, with a configuration the test chooses.
fn emit_with(source: &str, wide: bool, config: &config::Config) -> String {
    let mut report = Report::new();
    let path = Path::new("weft/components/Card.ui.vue");
    let mut component = read_vue::read(path, source, &mut report)
        .unwrap_or_else(|| panic!("{}", report.render(Color::Never, false)));
    let tokens = tokens(wide);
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
    let files = Compose
        .emit(&context)
        .expect("the emitter reported a problem");
    assert_eq!(files.len(), 1);
    assert_eq!(files[0].path, Path::new("Card.kt"));
    files[0].text.clone()
}

fn support(wide: bool) -> Vec<plugin::Generated> {
    let config = config::Config::default();
    let tokens = tokens(wide);
    let adapters = adapters();
    let context = SupportContext {
        config: &config,
        tokens: &tokens,
        adapters: &adapters,
        capabilities: &pass::Capabilities::new(),
        components: &[],
        weft_version: "0.0.0",
    };
    Compose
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
fn writes_a_composable_with_its_parameters_and_state() {
    let kotlin = emit(CARD, false);
    assert!(kotlin.contains("@Composable"), "{kotlin}");
    assert!(kotlin.contains("fun Card("), "{kotlin}");
    assert!(kotlin.contains("title: String,"), "{kotlin}");
    assert!(kotlin.contains("count: Double,"), "{kotlin}");
    // A lambda taking an argument names it, even to ignore it: Kotlin reads a bare `{}` as a
    // lambda of no arguments, which is a different type. The argument keeps the name the author
    // gave it, so a caller reads what the value is rather than only what type it is.
    assert!(
        kotlin.contains("onOpen: (id: String) -> Unit = { _ -> },"),
        "{kotlin}"
    );
    assert!(
        kotlin.contains("var expanded by remember { mutableStateOf(false) }"),
        "{kotlin}"
    );
}

#[test]
fn the_package_follows_the_output_directory() {
    assert!(
        emit(CARD, false).contains("package weft.generated"),
        "no package"
    );
}

#[test]
fn primitives_become_the_real_compose_components() {
    let kotlin = emit(CARD, false);
    assert!(kotlin.contains("Column("), "{kotlin}");
    assert!(
        kotlin.contains("verticalArrangement = Arrangement.spacedBy(WeftSpace.md)"),
        "{kotlin}"
    );
    assert!(
        kotlin.contains(".background(WeftColor.surface)"),
        "{kotlin}"
    );
    assert!(kotlin.contains("style = WeftType.body"), "{kotlin}");
    assert!(kotlin.contains("color = WeftColor.ink"), "{kotlin}");
    assert!(kotlin.contains("onClick = { onOpen(title) }"), "{kotlin}");
}

/// A control answers over a finger's width and is still drawn at the size the design gave it.
/// Written as a minimum size instead, a name plate carrying a fifteen-point follow came out fifty
/// tall and covered half the face behind it.
/// A control answers over the whole of its own box here without being asked, so nothing is added
/// and above all no minimum: one grew the drawing, and a name plate carrying a fifteen-point
/// follow came out fifty tall and covered the face behind it.
#[test]
fn a_control_is_drawn_at_the_size_the_design_gave_it() {
    let kotlin = emit(CARD, false);
    assert!(
        !kotlin.contains("minHeight = 48.dp"),
        "a control's target must not grow its drawing"
    );
}

#[test]
fn an_import_is_written_only_for_what_the_component_uses() {
    let kotlin = emit(CARD, false);
    assert!(
        kotlin.contains("import androidx.compose.foundation.layout.Column"),
        "{kotlin}"
    );
    assert!(!kotlin.contains("layout.Row"), "{kotlin}");
    assert!(!kotlin.contains("lazy.LazyColumn"), "{kotlin}");
    assert!(!kotlin.contains("HorizontalDivider"), "{kotlin}");
}

#[test]
fn a_token_that_varies_by_width_makes_the_composable_read_the_width() {
    let kotlin = emit(CARD, true);
    assert!(
        kotlin.contains("WeftWidthReader { weftWidth ->"),
        "{kotlin}"
    );
    assert!(kotlin.contains("WeftSpace.md(weftWidth)"), "{kotlin}");
}

#[test]
fn a_lazy_list_keys_its_items() {
    let kotlin = emit(
        "<script setup lang=\"ts\">\nconst props = defineProps<{ posts: string[] }>()\n\
         defineOptions({ fixedLayout: true })\n</script>\n\
         <template><List><Text v-for=\"post in posts\" :key=\"post\">{{ post }}</Text></List></template>",
        false,
    );
    assert!(kotlin.contains("LazyColumn("), "{kotlin}");
    assert!(
        kotlin.contains("items(posts, key = { it }) { post ->"),
        "{kotlin}"
    );
}

#[test]
fn a_toggle_sets_the_state_to_its_opposite() {
    let kotlin = emit(
        "<script setup lang=\"ts\">\nconst expanded = ref(false)\n</script>\n\
         <template><Button a11y-label=\"More\" @tap=\"expanded = !expanded\"><Text>More</Text></Button></template>",
        false,
    );
    assert!(
        kotlin.contains("onClick = { expanded = !expanded }"),
        "{kotlin}"
    );
}

#[test]
fn previews_cover_every_required_width_in_both_appearances() {
    let kotlin = emit(CARD, false);
    for class in ir::WidthClass::REQUIRED {
        assert!(
            kotlin.contains(&format!("widthDp = {}", class.preview_width())),
            "{kotlin}"
        );
    }
    assert!(kotlin.contains("WeftTheme(dark = true)"), "{kotlin}");
    assert!(kotlin.contains("WeftTheme(dark = false)"), "{kotlin}");
}

#[test]
fn the_support_files_carry_the_tokens_the_width_and_the_theme() {
    let files = support(false);
    let names: Vec<String> = files.iter().map(|f| f.path.display().to_string()).collect();
    assert_eq!(
        names,
        vec!["WeftTokens.kt", "WeftWidth.kt", "WeftSupport.kt"]
    );

    let tokens = &files[0].text;
    assert!(tokens.contains("object WeftColor {"), "{tokens}");
    assert!(tokens.contains("get() = if (weftIsDark())"), "{tokens}");
    assert!(tokens.contains("val md: Dp = 12.dp"), "{tokens}");

    let width = &files[1].text;
    assert!(
        width.contains("enum class WeftWidthClass(val minWidthDp: Int)"),
        "{width}"
    );
    assert!(width.contains("Compact(0)"), "{width}");
    assert!(width.contains("BoxWithConstraints"), "{width}");

    let helpers = &files[2].text;
    assert!(helpers.contains("fun WeftTheme("), "{helpers}");
    assert!(helpers.contains("isSystemInDarkTheme()"), "{helpers}");
}

#[test]
fn every_block_comment_opens_and_closes_once() {
    for file in support(false) {
        let opens = file.text.matches("/**").count();
        let closes = file.text.matches("*/").count();
        assert_eq!(
            opens,
            closes,
            "{} has {opens} openers and {closes} closers",
            file.path.display()
        );
    }
}

#[test]
fn a_token_that_varies_is_a_function_of_the_width_class() {
    let files = support(true);
    assert!(
        files[0]
            .text
            .contains("fun md(weftWidth: WeftWidthClass): Dp ="),
        "{}",
        files[0].text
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
fn every_width_class_belongs_to_a_branch() {
    let kotlin = emit(SHELL, false);
    // A class with no arm of its own draws the next smaller one, so each branch covers a group.
    assert!(
        kotlin.contains("WeftWidthClass.Compact, WeftWidthClass.Medium -> {"),
        "{kotlin}"
    );
    assert!(
        kotlin
            .contains("WeftWidthClass.Expanded, WeftWidthClass.Large, WeftWidthClass.Xlarge -> {"),
        "{kotlin}"
    );
    assert!(!kotlin.contains("else -> {"), "{kotlin}");
}

#[test]
fn a_switch_on_the_window_is_handed_the_window() {
    let kotlin = emit(SHELL, false);
    assert!(
        kotlin.contains("WeftWindowWidthReader { weftWindowWidth ->"),
        "{kotlin}"
    );
    assert!(kotlin.contains("when (weftWindowWidth) {"), "{kotlin}");
}

#[test]
fn the_support_carries_a_reader_for_the_window() {
    let files = support(false);
    let width = files
        .iter()
        .find(|file| file.path.ends_with("WeftWidth.kt"))
        .expect("the width module");
    assert!(
        width.text.contains("fun WeftWindowWidthReader"),
        "{}",
        width.text
    );
    assert!(
        width.text.contains("LocalConfiguration.current"),
        "{}",
        width.text
    );
}

#[test]
fn a_model_is_imported_by_type_from_the_package_the_project_names() {
    let source = r#"
<script setup lang="ts">
import type { Post } from '@app/models'

const props = defineProps<{ post: Post }>()
</script>

<template>
  <Text :type="type.body" :foreground="color.ink">{{ post.title }}</Text>
</template>
"#;
    // A JavaScript package name is no Kotlin package, so nothing is imported for it.
    assert!(
        !emit(source, false).contains("import @"),
        "{}",
        emit(source, false)
    );

    let mut config = config::Config::default();
    config
        .models
        .set(ir::Target::known(ir::Target::ANDROID), "com.app.models");
    let written = emit_with(source, false, &config);
    // Kotlin imports the type, not the package it is in.
    assert!(written.contains("import com.app.models.Post"), "{written}");
}

/// A prop typed as a design token names a Kotlin type whether or not the body mentions one of
/// that kind, so the import follows the kind. Only a colour was covered before, and a component
/// taking a text style, a length or anything else named a type Kotlin had never heard of.
#[test]
fn a_token_prop_brings_the_type_it_names() {
    let kotlin = emit(
        r#"
<script setup lang="ts">
// A word, set and spaced the way a caller asks.
const props = withDefaults(defineProps<{ said: string; style?: TypeStyle; room?: Length }>(), {
  style: 'type.body',
  room: 'space.md',
})
</script>

<template>
  <Text :type="props.style" :padding="props.room">{{ said }}</Text>
</template>
"#,
        false,
    );
    assert!(
        kotlin.contains("import androidx.compose.ui.text.TextStyle"),
        "{kotlin}"
    );
    assert!(
        kotlin.contains("import androidx.compose.ui.unit.Dp"),
        "{kotlin}"
    );
}

/// A nudge worked out from a value carries its units around the whole of what says how far, not on
/// the end of it: `run / 2 - through * run` with `.dp` on the last term is a number times a length,
/// which Kotlin refuses.
#[test]
fn a_worked_out_nudge_carries_its_units_around_the_whole_of_it() {
    let kotlin = emit(
        r#"
<script setup lang="ts">
const props = defineProps<{ run: number; through: number }>()
</script>

<template>
  <VStack :nudge-x="props.run / 2.0 - props.through * props.run" />
</template>
"#,
        false,
    );
    assert!(
        kotlin.contains(".offset(x = (run / 2.0 - through * run).dp"),
        "{kotlin}"
    );
}
