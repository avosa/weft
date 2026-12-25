<script setup lang="ts">
// A word in one of three colours, chosen between in one expression. The choice inside the choice
// is bracketed, because Swift reads the operator from the right and nothing else does.
const props = withDefaults(defineProps<{ word: string; won?: boolean; chosen?: boolean }>(), { won: false, chosen: false })
</script>

<template>
  <Text :type="type.body" :foreground="won ? color.ink : (chosen ? color.inkMuted : color.surface)">{{ word }}</Text>
</template>
