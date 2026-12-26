<script setup lang="ts">
// A word that changes colour, moving quickly for somebody who asked for less movement and
// settling for everybody else.
const props = withDefaults(defineProps<{ said: string; chosen?: boolean }>(), { chosen: false })
</script>

<template>
  <VStack :motion="weftStillPreferred ? duration.quick : duration.settle" :motion-value="chosen">
    <Text :type="type.body" :foreground="chosen ? color.accent : color.ink">{{ said }}</Text>
  </VStack>
</template>
