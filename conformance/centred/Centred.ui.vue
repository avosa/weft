<script setup lang="ts">
// A label held to the whole of its row centres its lines, as a label held to a stated width does;
// a row's share is a width too.
const props = defineProps<{ word: string; aside: string }>()
</script>

<template>
  <HStack :spacing="space.xs">
    <Text :type="type.body" :foreground="color.ink" width="fill">{{ word }}</Text>
    <Text :type="type.body" :foreground="color.ink" :width="64">{{ aside }}</Text>
  </HStack>
</template>
