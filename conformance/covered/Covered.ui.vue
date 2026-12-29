<script setup lang="ts">
// A tile with a mark drawn over its corner.
//
// An overlay is not a stack: a stack takes the size of the largest thing in it, and an overlay
// takes the size of what it is drawn over. The difference is a hairline that follows a bubble's
// edge against one that decides how big the bubble is, and every platform spells it differently —
// a modifier here, a box that does not grow on Android, a positioned layer in a browser.
const props = defineProps<{ title: string; markLabel: string }>()
</script>

<template>
  <VStack :spacing="space.xs" :padding="space.md" :background="color.surface" :radius="radius.lg">
    <Text :type="type.headline" :foreground="color.ink">{{ title }}</Text>
    <Overlay align="topTrailing">
      <Text :type="type.footnote" weight="heavy" :foreground="color.accent">{{ props.markLabel }}</Text>
    </Overlay>
  </VStack>
</template>
