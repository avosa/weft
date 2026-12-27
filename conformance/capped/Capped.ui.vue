<script setup lang="ts">
// A panel that is as tall as what is on it, up to a share of the screen it rises over: a short one
// hugs its rows and a long one stops at its cap.
const props = defineProps<{ cap: number; screen: number }>()
</script>

<template>
  <VStack max-width="fill" height="givenMax(screen * cap)" :background="color.ink">
    <Spacer />
  </VStack>
</template>
