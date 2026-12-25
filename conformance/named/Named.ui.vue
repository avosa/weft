<script setup lang="ts">
const props = defineProps<{ title: string }>()
</script>

<template>
  <HStack :spacing="space.sm">
    <Slot name="mark" />
    <Text :type="type.headline" :foreground="color.ink">{{ title }}</Text>
    <Spacer />
    <Slot name="trailing" />
  </HStack>
</template>
