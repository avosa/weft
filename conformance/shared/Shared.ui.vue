<script setup lang="ts">
// A ring that leaves and fades, starting a third of the way into its own turn so three of them
// read as sound going out rather than one ring blinking.
const out = weftLoop(duration.settle, { share: 0.33 })
</script>

<template>
  <VStack width="fixed(40)" height="fixed(40)" :background="color.accent" :radius="radius.pill" :opacity="1.0 - out" :scale="1.0 + out * 2.4">
    <Spacer />
  </VStack>
</template>
