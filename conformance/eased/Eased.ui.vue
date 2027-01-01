<script setup lang="ts">
// A card that changes on the curve the design names, rather than on whatever each platform eases
// with: the same four numbers reach all three.
const props = defineProps<{ said: string; shown: boolean }>()
</script>

<template>
  <VStack
    :spacing="space.sm"
    :padding="space.md"
    :background="color.surface"
    :motion="duration.quick"
    :motion-value="shown"
    :curve="curve.brisk"
  >
    <Text :type="type.body" :foreground="color.ink">{{ said }}</Text>
  </VStack>
</template>
