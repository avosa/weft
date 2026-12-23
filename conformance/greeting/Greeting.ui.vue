<script setup lang="ts">
// A greeting with a title, a detail and one button.
const props = defineProps<{ title: string; detail: string }>()
const emit = defineEmits<{ open: [] }>()
</script>

<template>
  <VStack :spacing="space.md" :padding="space.lg" :background="color.surface" width="fill">
    <Text :type="type.headline" :foreground="color.ink">Hello {{ title }}, welcome</Text>
    <Text :type="type.body" :foreground="color.inkMuted">{{ detail }}</Text>
    <Button a11y-label="Open" @tap="emit('open')">
      <Text :type="type.headline" :foreground="color.accent">Open</Text>
    </Button>
  </VStack>
</template>
