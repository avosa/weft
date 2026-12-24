<script setup lang="ts">
// A card with a hairline in the same shape its corners have.
const props = defineProps<{ title: string }>()
</script>

<template>
  <VStack :spacing="space.sm" :padding="space.md" :background="color.surface" :radius="radius.lg" :border="color.border" :border-width="1">
    <Text :type="type.headline" :foreground="color.ink">{{ title }}</Text>
  </VStack>
</template>
