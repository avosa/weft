<script setup lang="ts">
// Whether a word has anything in it, and whether a list does. Counting a thing and comparing the
// count to nothing is asking whether it is empty, which every language spells with a word of its
// own, so all three read back as the same question rather than as the same arithmetic.
const props = defineProps<{ word: string; names: string[] }>()
</script>

<template>
  <VStack :spacing="space.xs">
    <Text v-if="word.length !== 0" :type="type.body" :foreground="color.ink">{{ word }}</Text>
    <Text v-if="names.length === 0" :type="type.footnote" :foreground="color.inkMuted">{{ word }}</Text>
  </VStack>
</template>
