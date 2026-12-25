<script setup lang="ts">
const props = withDefaults(defineProps<{ said: string; chosen?: boolean }>(), { chosen: false })
</script>

<template>
  <VStack :motion="duration.liquid" :motion-value="chosen">
    <Text :type="type.body" :foreground="chosen ? color.accent : color.ink">{{ said }}</Text>
  </VStack>
</template>
