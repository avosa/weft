<script setup lang="ts">
const props = defineProps<{ said: string }>()
</script>

<template>
  <Text :type="type.body" :foreground="color.ink" :padding-x="space.md" :padding-top="space.xxs">{{ said }}</Text>
</template>
