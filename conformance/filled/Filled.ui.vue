<script setup lang="ts">
// A card on the fill that runs between two colours.
const props = defineProps<{ title: string }>()
</script>

<template>
  <VStack :spacing="space.sm" :padding="space.md" :background="gradient.money" :radius="radius.lg">
    <Text :type="type.headline" :foreground="color.ink">{{ title }}</Text>
  </VStack>
</template>
