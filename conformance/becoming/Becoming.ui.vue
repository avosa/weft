<script setup lang="ts">
// A gauge that pops the moment a count runs past what there is room for, and then holds still.
//
// Not when it arrives, and not while it stays past: the one moment it crosses. A component that
// could only say "when I arrive" had to say nothing at all here, because arriving is not what
// happened — a reader typed one letter too many, and the thing that says so has to say it then.
//
// Somebody who asked for less movement is given it already in place.
const props = withDefaults(defineProps<{ said: string; over?: boolean }>(), { over: false })
const popped = weftOnce(duration.quick, { on: over })
</script>

<template>
  <Text :type="type.body" :foreground="over ? color.accent : color.inkMuted" :scale="1 + popped * 0.14">{{ said }}</Text>
</template>
