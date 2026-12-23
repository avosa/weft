<script setup lang="ts">
const props = defineProps<{ title: string; detail: string }>()
const emit = defineEmits<{ compose: [] }>()
</script>

<template>
  <!--
    The shell switches on the window, not on the space its parent gives it: a phone shows one
    column whatever the container is, and a tablet shows the wider arrangement.
  -->
  <Adaptive by-window>
    <template #compact>
      <VStack :spacing="space.md" :padding="space.lg" :background="color.surface" width="fill">
        <Text :type="type.headline" :foreground="color.ink">{{ title }}</Text>
        <Text :type="type.body" :foreground="color.inkMuted">{{ detail }}</Text>
        <Button a11y-label="Compose" @tap="emit('compose')">
          <Text :type="type.headline" :foreground="color.accent">New</Text>
        </Button>
      </VStack>
    </template>
    <template #expanded>
      <HStack :spacing="space.lg" :padding="space.xl" :background="color.surface" width="fill">
        <VStack :spacing="space.sm" width="max(320)">
          <Text :type="type.largeTitle" :foreground="color.ink">{{ title }}</Text>
          <Button a11y-label="Compose" @tap="emit('compose')">
            <Text :type="type.headline" :foreground="color.accent">New</Text>
          </Button>
        </VStack>
        <Text :type="type.body" :foreground="color.inkMuted">{{ detail }}</Text>
      </HStack>
    </template>
  </Adaptive>
</template>
