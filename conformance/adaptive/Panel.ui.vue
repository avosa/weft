<script setup lang="ts">
const props = defineProps<{ title: string; detail: string }>()
</script>

<template>
  <VStack :spacing="{ compact: space.sm, expanded: space.lg }" :background="color.surface">
    <Text :type="type.headline" :foreground="color.ink">{{ title }}</Text>
    <Adaptive>
      <template #compact>
        <Text :type="type.body" :foreground="color.inkMuted" :line-limit="2">{{ detail }}</Text>
      </template>
      <template #expanded>
        <Text :type="type.body" :foreground="color.ink">{{ detail }}</Text>
      </template>
    </Adaptive>
  </VStack>
</template>
