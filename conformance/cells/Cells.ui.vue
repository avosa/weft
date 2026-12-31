<script setup lang="ts">
// Four cells in a grid, one of them only when asked for: a grid holds what is written into it,
// not only what a loop puts there.
const props = withDefaults(defineProps<{ more?: boolean }>(), { more: false })
</script>

<template>
  <Grid :columns="2" :spacing="space.xs">
    <Text :type="type.body" :foreground="color.ink">One</Text>
    <Text :type="type.body" :foreground="color.ink">Two</Text>
    <Text v-if="more" :type="type.body" :foreground="color.ink">Three</Text>
  </Grid>
</template>
