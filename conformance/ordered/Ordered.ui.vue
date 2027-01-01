<script setup lang="ts">
// A card whose alert is read before the heading above it, wherever it is written: the order a
// reader walks a screen is the design's, not the order the markup happens to take.
const props = defineProps<{ title: string; alert: string }>()
</script>

<template>
  <VStack :spacing="space.sm" align="leading">
    <Text :type="type.headline" :foreground="color.ink" a11y-heading>{{ title }}</Text>
    <Text :type="type.body" :foreground="color.ink" :a11y-order="2">{{ alert }}</Text>
  </VStack>
</template>
