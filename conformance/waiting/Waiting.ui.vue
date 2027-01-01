<script setup lang="ts">
// A row that says something is on its way: the waiting mark in the accent beside the word for
// it, a second mark at its own size and in the ink it falls back to, a rule under the row in the
// separator it falls back to, and another in the colour it is given.
const props = defineProps<{ word: string }>()
</script>

<template>
  <VStack :spacing="space.sm" align="leading">
    <HStack :spacing="space.sm">
      <Progress :foreground="color.accent" />
      <Text :type="type.body" :foreground="color.ink">{{ word }}</Text>
    </HStack>
    <Progress :width="16" :height="16" />
    <Divider />
    <Divider :foreground="color.accent" />
  </VStack>
</template>
