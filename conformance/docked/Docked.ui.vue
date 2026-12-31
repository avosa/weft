<script setup lang="ts">
// A chip docked above a stage's foot: the height it sits above is a number the caller measured,
// its edge is a hair or two wide by who it is, its corners round or a pill by its size, and its
// count fills the chip and centres on both axes.
const props = withDefaults(defineProps<{ count: string; above?: number; loud?: boolean; small?: boolean }>(), { above: 8, loud: false, small: false })
</script>

<template>
  <Text :type="type.body" :foreground="color.ink" width="fill" height="fill" :radius="small ? radius.pill : 11" :border="color.ink" :border-width="loud ? 2 : 1.5" :padding-bottom="above">{{ count }}</Text>
</template>
