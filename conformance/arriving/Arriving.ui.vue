<script setup lang="ts">
// A mark that pops as it arrives: it settles into place once, the way something landing does, and
// then stays. A card already on the screen does not pop again. Somebody who asked for less
// movement is given it already in place.
const props = defineProps<{ said: string }>()
const landed = weftOnce(duration.quick)
</script>

<template>
  <Text :type="type.headline" :foreground="color.accent" :scale="1 + landed * 0.12">{{ said }}</Text>
</template>
