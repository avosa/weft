<script setup lang="ts">
const props = defineProps<{ said: string }>()
</script>

<template>
  <VStack>
    <Text :type="type.body" :line-spacing="4" :tracking="0.4" :foreground="color.ink">{{ said }}</Text>
  </VStack>
</template>
