<script setup lang="ts">
// A word that is one of a set, lit when it is the chosen one, and said to be so.
const props = withDefaults(defineProps<{ word: string; on?: boolean }>(), { on: false })
const emit = defineEmits<{ pick: [] }>()
</script>

<template>
  <Button :a11y-label="word" :a11y-selected="on" @tap="emit('pick')">
    <Text :type="type.body" :foreground="color.ink">{{ word }}</Text>
  </Button>
</template>
