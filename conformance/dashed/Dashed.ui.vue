<script setup lang="ts">
// The outline of something that is not there yet: a block drawn in dashes, in the shape of what is
// coming. A solid edge would read as a thing in its own right.
const props = withDefaults(defineProps<{ said?: string }>(), { said: '' })
</script>

<template>
  <VStack width="fill" :padding="space.md" :radius="radius.lg" :border="color.border" :border-width="1" :border-dash="6">
    <Text :type="type.footnote" :foreground="color.inkMuted">{{ said }}</Text>
  </VStack>
</template>
