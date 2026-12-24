<script setup lang="ts">
const props = defineProps<{ title: string; detail: string; action: string }>()
const emit = defineEmits<{ start: [] }>()
</script>

<template>
  <VStack :spacing="space.md" :padding="space.xl" :background="color.surface" width="fill">
    <Spacer />
    <Image a11y-hidden />
    <Text :type="type.largeTitle" :foreground="color.ink">{{ title }}</Text>
    <Text :type="type.body" :foreground="color.inkMuted">{{ detail }}</Text>
    <!-- A phrase from the app's own catalogue, which every client already carries a `t` for. -->
    <Text :type="type.footnote" :foreground="color.inkMuted">{{ t('chat.nothing.here.yet') }}</Text>
    <Button :a11y-label="action" @tap="emit('start')">
      <Text :type="type.headline" :foreground="color.onAccent">{{ action }}</Text>
    </Button>
    <Spacer />
  </VStack>
</template>
