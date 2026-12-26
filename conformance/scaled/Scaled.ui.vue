<script setup lang="ts">
// A word that breathes: it shrinks a little and fades a little and comes back, so a glance reads
// something live rather than something stuck. Somebody who asked for less movement is given it at
// its full size.
const props = defineProps<{ said: string }>()
const breath = weftSway(duration.settle)
</script>

<template>
  <Text :type="type.body" :foreground="color.accent" :scale="1 - breath * 0.2" :opacity="1 - breath * 0.45">{{ said }}</Text>
</template>
