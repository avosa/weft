<script setup lang="ts">
const props = defineProps<{ lines: string[] }>()
</script>

<template>
  <Scroll anchor="bottom">
    <VStack :spacing="space.xs">
      <Text v-for="line in lines" :key="line" :type="type.body" :foreground="color.ink">{{ line }}</Text>
    </VStack>
  </Scroll>
</template>
