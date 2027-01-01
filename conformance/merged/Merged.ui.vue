<script setup lang="ts">
// A count and what it counts, read as one thing rather than as two: a reader meeting "12" and
// "unread" apart has to put them together itself, which is a guess about word order.
const props = defineProps<{ count: string; said: string }>()
</script>

<template>
  <HStack :spacing="space.xs" a11y-merge>
    <Text :type="type.body" :foreground="color.ink">{{ count }}</Text>
    <Text :type="type.footnote" :foreground="color.ink">{{ said }}</Text>
  </HStack>
</template>
