<script setup lang="ts">
// The dot that says a call is running: it breathes from full to faint and back, which reads as
// something live rather than something blinking. Somebody who asked for less movement is given the
// dot at full, which still says the call is on without anything moving on their screen.
const breath = weftSway(duration.quick)
</script>

<template>
  <VStack width="fill" :background="color.accent" :opacity="1 - breath * 0.6" :radius="radius.pill" a11y-hidden>
    <Spacer />
  </VStack>
</template>
