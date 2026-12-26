<script setup lang="ts">
// The sweep that says a surface is still fetching: a soft band travelling across the block and
// starting again, so it reads as a gentle pulse rather than a hard line crossing. Somebody who
// asked for less movement is given the block at rest.
const props = withDefaults(defineProps<{ corner?: Corner }>(), { corner: radius.sm })
const phase = weftLoop(duration.settle)
</script>

<template>
  <VStack width="fill" :background="color.surface" :opacity="0.4 + phase * 0.3" :radius="props.corner">
    <Spacer />
  </VStack>
</template>
