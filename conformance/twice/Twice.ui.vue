<script setup lang="ts">
// A picture that opens on one tap and is loved on two: the single waits out the beat a second
// tap would land in, so a double never opens.
const props = defineProps<{ name: string; label: string }>()
const emit = defineEmits<{ open: []; love: [] }>()
</script>

<template>
  <Button :a11y-label="label" @tap="emit('open')" @double-tap="emit('love')">
    <Text :type="type.body" :foreground="color.ink">{{ name }}</Text>
  </Button>
</template>
