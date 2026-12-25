<script setup lang="ts">
// A component the host supplies, nudged from where the layout put it. Where a thing is drawn is
// Weft's word about the box around it, never a parameter the host's own component declares.
defineOptions({ fixedLayout: true })
const props = defineProps<{ said: string }>()
</script>

<template>
  <ZStack :width="88" :height="88">
    <Welcome :name="said" :nudge-x="-6" :nudge-y="2" :opacity="0.8" />
  </ZStack>
</template>
