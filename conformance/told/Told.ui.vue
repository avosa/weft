<script setup lang="ts">
// A bar as tall as it is told: the gauge a level is drawn as, where how tall is the level itself
// rather than a number known when this was written.
const props = defineProps<{ tall: number }>()
</script>

<template>
  <VStack width="fixed(3)" height="given(tall)" :background="color.accent" :radius="radius.pill">
    <Spacer />
  </VStack>
</template>
