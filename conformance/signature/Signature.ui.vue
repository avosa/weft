<script setup lang="ts">
const props = withDefaults(defineProps<{
  title: string
  count: number
  ratio: number
  live: boolean
  names: string[]
  note?: string
  size: 'small' | 'large'
  compact?: boolean
}>(), {
  compact: false,
})
const emit = defineEmits<{ pick: [string, number]; close: [] }>()
const expanded = ref(false)
const total = computed(() => count + names.count)
</script>

<template>
  <VStack :spacing="space.sm">
    <Text :type="type.headline" :foreground="color.ink">{{ title }}</Text>
    <Text v-if="live" :type="type.body" :foreground="color.ink">{{ total }}</Text>
    <Text v-else-if="ratio > 0.5" :type="type.body" :foreground="color.inkMuted">{{ ratio }}</Text>
    <Text v-else :type="type.body" :foreground="color.inkMuted">{{ note }}</Text>
    <Button a11y-label="Toggle" @tap="expanded = !expanded">
      <Text :type="type.body" :foreground="color.accent">More</Text>
    </Button>
    <Button a11y-label="Close" @tap="emit('close')">
      <Text :type="type.body" :foreground="color.accent">Close</Text>
    </Button>
  </VStack>
</template>
