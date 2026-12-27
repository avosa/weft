<script setup lang="ts">
// A panel rising from the bottom edge: rounded where it meets the room, square where it meets the
// screen, because a corner there would show the screen through it.
</script>

<template>
  <VStack max-width="fill" height="fixed(200)" :background="color.ink" :radius-top="radius.lg">
    <Spacer />
  </VStack>
</template>
