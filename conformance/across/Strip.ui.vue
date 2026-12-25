<script setup lang="ts">
const props = defineProps<{ words: string[] }>()
</script>

<template>
  <Scroll axis="horizontal">
    <HStack :spacing="space.sm">
      <Text v-for="word in words" :key="word" :type="type.body" :foreground="color.ink">{{ word }}</Text>
    </HStack>
  </Scroll>
</template>
