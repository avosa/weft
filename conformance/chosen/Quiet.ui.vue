<script setup lang="ts">
const props = withDefaults(defineProps<{ word: string; quiet?: boolean }>(), { quiet: false })
</script>

<template>
  <VStack>
    <Text :type="type.body" :weight="quiet ? 'regular' : 'semibold'" :foreground="color.ink">{{ word }}</Text>
  </VStack>
</template>
