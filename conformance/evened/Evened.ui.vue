<script setup lang="ts">
// A box that either shares its row's width evenly or takes only the width of what is inside it:
// the same box, filling or hugging, which is one width said with a condition.
const props = withDefaults(defineProps<{ even?: boolean }>(), { even: false })
</script>

<template>
  <VStack max-width="fillWhen(even)" :background="color.surface">
    <Spacer />
  </VStack>
</template>
