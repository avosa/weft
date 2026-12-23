<script setup lang="ts">
const props = defineProps<{ name: string }>()
</script>

<template>
  <VStack :spacing="space.md" :background="color.surface">
    <Text :type="type.body" :foreground="color.ink">Hello, {{ name }}</Text>
  </VStack>
</template>
