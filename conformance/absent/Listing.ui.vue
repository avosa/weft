<script setup lang="ts">
const props = withDefaults(defineProps<{ label: string; names?: string[] }>(), { names: () => [] })
</script>

<template>
  <VStack :spacing="space.xs" :a11y-label="label">
    <Text v-for="name in names" :key="name" :type="type.body" :foreground="color.ink">{{ name }}</Text>
  </VStack>
</template>
