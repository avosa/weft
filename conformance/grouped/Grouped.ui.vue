<script setup lang="ts">
// Two words that come and go together. A condition holding two things groups them; it does not
// arrange them, so the row around them stays one row.
const props = withDefaults(defineProps<{ title: string; note: string; shown?: boolean }>(), { shown: false })
</script>

<template>
  <HStack :spacing="space.sm">
    <template v-if="shown">
      <Text :type="type.headline" :foreground="color.ink">{{ title }}</Text>
      <Text :type="type.footnote" :foreground="color.ink">{{ note }}</Text>
    </template>
  </HStack>
</template>
