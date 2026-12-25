<script setup lang="ts">
// How many characters a word has, and how many names a list holds. Each language spells a count
// its own way — `.count` in Swift, `.count()` in Kotlin, `.length` in TypeScript — and every reader reads
// back what its own emitter writes.
const props = defineProps<{ word: string; names: string[] }>()
</script>

<template>
  <VStack :spacing="space.xs">
    <Text v-if="word.length !== 0" :type="type.body" :foreground="color.ink">{{ word }}</Text>
    <Text v-if="names.length !== 0" :type="type.footnote" :foreground="color.inkMuted">{{ word }}</Text>
  </VStack>
</template>
