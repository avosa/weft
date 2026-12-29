<script setup lang="ts">
// A card on the fill that runs between two colours, or on a flat one where the caller says so.
//
// The choice is the point: a fill that is a gradient on one branch and a colour on another is two
// types, and every platform has its own way of answering with one of them. Compose reads the
// colour as the single-stop brush it already is; SwiftUI erases both branches to one style; the
// browser has no types to reconcile. Without this trio each platform's own compiler was the only
// thing that would have said so, and only for whichever project happened to write one.
const props = withDefaults(defineProps<{ title: string; flat?: boolean }>(), { flat: false })
</script>

<template>
  <VStack
    :spacing="space.sm"
    :padding="space.md"
    :background="props.flat ? color.surface : gradient.money"
    :radius="radius.lg"
  >
    <Text :type="type.headline" :foreground="color.ink">{{ title }}</Text>
  </VStack>
</template>
