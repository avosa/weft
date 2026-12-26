<script setup lang="ts">
// A seat that is there and cannot be taken: the row still says who is in it, and answers nothing.
const props = defineProps<{ name: string; taken: boolean }>()
const emit = defineEmits<{ take: [] }>()
</script>

<template>
  <Button :a11y-label="name" :disabled="taken" :opacity="taken ? 0.5 : 1.0" @tap="emit('take')">
    <Text :type="type.body" :foreground="color.ink">{{ name }}</Text>
  </Button>
</template>
