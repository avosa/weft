<script setup lang="ts">
// A row with a column of two lines that each push a word to their far edge, and a glyph after
// the column: the column takes the row's leftover room, and the glyph keeps its own.
const props = defineProps<{ name: string; said: string; when: string; count: string; tail: string }>()
</script>

<template>
  <HStack :spacing="space.md" width="fill">
    <VStack :spacing="space.xxs" align="leading">
      <HStack :spacing="space.xs">
        <Text :type="type.body" :foreground="color.ink">{{ name }}</Text>
        <Spacer />
        <Text :type="type.footnote" :foreground="color.ink">{{ when }}</Text>
      </HStack>
      <HStack :spacing="space.xs">
        <Text :type="type.footnote" :foreground="color.ink">{{ said }}</Text>
        <Spacer />
        <Text :type="type.footnote" :foreground="color.ink">{{ count }}</Text>
      </HStack>
    </VStack>
    <Text :type="type.body" :foreground="color.ink">{{ tail }}</Text>
  </HStack>
</template>
