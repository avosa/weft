<script setup lang="ts">
// A bar that fills a share of what holds it. The share is a width rather than a drawing, so no
// platform measures anything: each says a fraction of the parent in its own words.
const props = defineProps<{ share: number; label: string }>()
</script>

<template>
  <ZStack height="fixed(8)" :width-share="share" :background="color.surface" :a11y-label="label">
    <Spacer />
  </ZStack>
</template>
