<script setup lang="ts">
// A component whose root asks for nothing of its own: whoever draws it still places it, clips it and grounds it, so the root carries the caller's modifier on every target.
const props = defineProps<{ name: string }>()
</script>

<template>
  <VStack :spacing="space.xs">
    <Text :type="type.body" :foreground="color.ink">{{ name }}</Text>
  </VStack>
</template>
