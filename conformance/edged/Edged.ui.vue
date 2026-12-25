<script setup lang="ts">
const props = defineProps<{ said: string }>()
</script>

<template>
  <VStack :padding-top="weftSafeTop" :padding-bottom="weftSafeBottom">
    <Text :type="type.body" :foreground="color.ink">{{ said }}</Text>
  </VStack>
</template>
