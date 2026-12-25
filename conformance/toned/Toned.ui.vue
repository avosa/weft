<script setup lang="ts">
// A word in the colour a caller asks for, which is the brand colour when nobody asks.
const props = withDefaults(defineProps<{ word: string; tone?: Colour }>(), { tone: color.accent })
</script>

<template>
  <Text :type="type.footnote" :foreground="tone">{{ word }}</Text>
</template>
