<script setup lang="ts">
// A shell that draws the greeting beside it.
const props = defineProps<{ title: string }>()
const emit = defineEmits<{ picked: [] }>()
</script>

<template>
  <VStack :spacing="space.md">
    <Greeting :name="title" @greet="emit('picked')" />
    <Text :type="type.body" :foreground="color.inkMuted">below</Text>
  </VStack>
</template>
