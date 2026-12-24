<script setup lang="ts">
// A phrase from the app's own catalogue, with and without a hole to fill.
const props = defineProps<{ name: string }>()
</script>

<template>
  <VStack :spacing="space.sm">
    <Text :type="type.headline" :foreground="color.ink">{{ t('feed.quote') }}</Text>
    <Text :type="type.body" :foreground="color.inkMuted">{{ t('feed.greeting', { name: name }) }}</Text>
  </VStack>
</template>
