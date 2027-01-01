<script setup lang="ts">
// A panel as tall as its rows, capped at a share of the screen only when it scrolls: the cap is nothing otherwise, which Compose says as a length not specified and the web as no style.
const props = withDefaults(defineProps<{ title: string; screen: number; scrolls?: boolean }>(), { scrolls: false })
</script>

<template>
  <VStack :spacing="space.sm" width="fill" height="givenMax(scrolls ? screen * 0.8 : undefined)" :background="color.ink">
    <Text :type="type.body" :foreground="color.surface">{{ title }}</Text>
  </VStack>
</template>
