<script setup lang="ts">
// A line of words that wraps at the edge of what holds it, like a paragraph: every word keeps
// its own width and the ones that do not fit take the next line.
const props = defineProps<{ first: string; second: string; third: string }>()
</script>

<template>
  <Flow :spacing="space.xs">
    <Text :type="type.body" :foreground="color.ink">{{ first }}</Text>
    <Text :type="type.body" :foreground="color.ink">{{ second }}</Text>
    <Text :type="type.body" :foreground="color.ink">{{ third }}</Text>
  </Flow>
</template>
