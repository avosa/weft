<script setup lang="ts">
// Two independent conditions, and one condition made of several operators.
const props = defineProps<{ count: number; note?: string; live: boolean }>()
</script>

<template>
  <VStack :spacing="space.sm">
    <Text v-if="count === 1 && live || count > 3" :type="type.headline" :foreground="color.ink">busy</Text>
    <Text v-if="note !== undefined" :type="type.body" :foreground="color.inkMuted">{{ note }}</Text>
  </VStack>
</template>
