<script setup lang="ts">
// A title a reader lists and jumps between, and the line under it that it heads.
const props = defineProps<{ title: string; line: string }>()
</script>

<template>
  <VStack :spacing="space.xs" align="leading">
    <Text :type="type.headline" :foreground="color.ink" a11y-heading>{{ title }}</Text>
    <Text :type="type.body" :foreground="color.ink">{{ line }}</Text>
  </VStack>
</template>
