//! Reading whole Vue components, with a loop's names in scope across the element.

mod shape;

use std::path::Path;

use ir::{Binding, Node, Primitive, Value};

const ROSTER: &str = r#"<script setup lang="ts">
const props = defineProps<{ names: string[] }>()
const emit = defineEmits<{ pick: [string] }>()
</script>

<template>
  <List>
    <Button v-for="name in names" :key="name" :a11y-label="name" @tap="emit('pick', name)">
      <Text>{{ name }}</Text>
    </Button>
  </List>
</template>
"#;

/// Read a component, failing with whatever the reader reported.
fn read(source: &str) -> ir::Component {
    let mut report = diag::Report::new();
    let component = read_vue::read(Path::new("Roster.ui.vue"), source, &mut report);
    assert!(
        !report.has_errors(),
        "{}",
        report.render(diag::Color::Never, false)
    );
    component.expect("a component")
}

#[test]
fn a_loop_binds_its_item_everywhere_in_its_body() {
    let component = read(ROSTER);
    let Some(Node::Each {
        item,
        key,
        list,
        body,
        ..
    }) = shape::each(&component.body)
    else {
        panic!("a loop")
    };
    assert_eq!(item, "name");
    assert_eq!(shape::binding(key), Some(Binding::LoopItem));
    assert_eq!(shape::binding(list), Some(Binding::Prop));

    let Node::Element { element } = body.as_ref() else {
        panic!("a button")
    };
    assert_eq!(element.kind.primitive(), Some(Primitive::Button));
    let label = element.a11y.label.as_ref().expect("a label");
    let Value::Expr { expr } = label else {
        panic!("an expression")
    };
    assert_eq!(shape::binding(expr), Some(Binding::LoopItem));
}

#[test]
fn the_key_belongs_to_the_loop_not_the_element() {
    let component = read(ROSTER);
    let Some(Node::Each { body, .. }) = shape::each(&component.body) else {
        panic!("a loop")
    };
    let Node::Element { element } = body.as_ref() else {
        panic!("a button")
    };
    assert!(
        element.attributes.iter().all(|a| a.name != "key"),
        "the key is the loop's, not an attribute: {:?}",
        element.attributes
    );
}

#[test]
fn a_loop_without_a_key_keys_on_the_item() {
    let source = ROSTER.replace(" :key=\"name\"", "");
    let component = read(&source);
    let Some(Node::Each { key, .. }) = shape::each(&component.body) else {
        panic!("a loop")
    };
    assert_eq!(shape::binding(key), Some(Binding::LoopItem));
}

#[test]
fn a_type_beside_undefined_is_that_type_optional() {
    let source = ROSTER.replace(
        "defineProps<{ names: string[] }>()",
        "defineProps<{ names: string[]; note: string | undefined }>()",
    );
    let component = read(&source);
    let note = component.prop("note").expect("the note");
    assert_eq!(note.ty, ir::Type::optional(ir::Type::Text));
    assert!(note.is_optional());
}

#[test]
fn a_union_of_names_beside_undefined_is_an_optional_enum() {
    let source = ROSTER.replace(
        "defineProps<{ names: string[] }>()",
        "defineProps<{ names: string[]; size: 'small' | 'large' | undefined }>()",
    );
    let component = read(&source);
    let size = component.prop("size").expect("the size");
    assert_eq!(
        size.ty,
        ir::Type::optional(ir::Type::Enum {
            cases: vec!["small".to_owned(), "large".to_owned()],
        })
    );
}

#[test]
fn the_comment_a_script_opens_with_documents_the_component() {
    let source = ROSTER.replace(
        "<script setup lang=\"ts\">",
        "<script setup lang=\"ts\">\n// What this roster is for.",
    );
    let component = read(&source);
    assert_eq!(component.doc.as_deref(), Some("What this roster is for."));
}
