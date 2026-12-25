<script setup lang="ts">
const props = defineProps<{ places: Whole; label: string }>()
</script>

<template>
  <HStack :spacing="space.xxs" :a11y-label="label">
    <ZStack v-for="(_, at) in places" :key="at" width="28" height="5" :background="color.accent">
      <Spacer />
    </ZStack>
  </HStack>
</template>
