<script setup lang="ts">
const props = defineProps<{ names: string[]; total: number }>()
const emit = defineEmits<{ pick: [string] }>()
const expanded = ref(false)
</script>

<template>
  <VStack :spacing="space.sm" :background="color.surface">
    <Text v-if="total == 0.0" :type="type.body" :foreground="color.inkMuted">None yet</Text>
    <Text v-else :type="type.headline" :foreground="color.ink">{{ total }}</Text>
    <List>
      <Button v-for="name in names" :key="name" :a11y-label="name" @tap="emit('pick', name)">
        <Text :type="type.body" :foreground="color.ink">{{ name }}</Text>
      </Button>
    </List>
    <Button a11y-label="Toggle" @tap="expanded = !expanded">
      <Text :type="type.body" :foreground="color.accent">More</Text>
    </Button>
  </VStack>
</template>
