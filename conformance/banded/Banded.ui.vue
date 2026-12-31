<script setup lang="ts">
// A bar two sides share by their points: each side's stretch is its share of the row, and the
// two together are the whole of it whatever the share.
const props = withDefaults(defineProps<{ share?: number }>(), { share: 0.5 })
</script>

<template>
  <HStack :spacing="space.xs" width="fill">
    <HStack :spacing="space.xs" :height="8" :width-share="share" :background="color.ink">
      <Spacer />
    </HStack>
    <HStack :spacing="space.xs" :height="8" :width-share="1.0 - share" :background="color.border">
      <Spacer />
    </HStack>
  </HStack>
</template>
