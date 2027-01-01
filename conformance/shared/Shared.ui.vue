<script setup lang="ts">
// Two or three places a caller fills: side by side, or one beside two stacked. A place filled
// under a row here and a column there carries no scope, and each takes the room it asks for.
const props = withDefaults(defineProps<{ count?: Whole }>(), { count: 2 })
</script>

<template>
  <HStack :spacing="space.xxxs" width="fill" height="fill">
    <Slot name="first" width="fill" height="fill" />
    <Slot v-if="count === 2" name="second" width="fill" height="fill" />
    <VStack v-if="count === 3" :spacing="space.xxxs" width="fill" height="fill">
      <Slot name="second" width="fill" height="fill" />
      <Slot name="third" width="fill" height="fill" />
    </VStack>
  </HStack>
</template>
