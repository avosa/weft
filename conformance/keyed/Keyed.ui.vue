<script setup lang="ts">
// A list drawn one row per thing, each row known by the thing's own name rather than by the whole
// of it. What a row is known by is said on the row and belongs to the loop around it.
const props = defineProps<{ names: string[] }>()
</script>

<template>
  <List>
    <Text v-for="name in names" :key="name" :type="type.body" :foreground="color.ink">{{ name }}</Text>
  </List>
</template>
