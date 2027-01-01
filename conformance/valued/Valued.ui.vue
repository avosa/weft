<script setup lang="ts">
// A dial's own figure, said apart from its name: a reader announcing it says the name once and
// the value every time it moves, which is why the two are told apart.
const props = defineProps<{ title: string; reading: string }>()
</script>

<template>
  <VStack :spacing="space.xs" align="leading">
    <Text :type="type.body" :foreground="color.ink">{{ title }}</Text>
    <Text :type="type.footnote" :foreground="color.ink" :a11y-label="title" :a11y-value="reading">{{ reading }}</Text>
  </VStack>
</template>
