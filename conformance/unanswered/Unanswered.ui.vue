<script setup lang="ts">
// A question with two answers, which starts with neither of them given.
const props = defineProps<{ question: string }>()
const said = ref<boolean | undefined>(undefined)
</script>

<template>
  <VStack :spacing="space.sm">
    <Text :type="type.body" :foreground="color.ink">{{ question }}</Text>
    <Button a11y-label="Yes" @tap="said = true">
      <Text :type="type.body" :foreground="said === true ? color.accent : color.inkMuted">Yes</Text>
    </Button>
    <Button a11y-label="No" @tap="said = false">
      <Text :type="type.body" :foreground="said === false ? color.accent : color.inkMuted">No</Text>
    </Button>
  </VStack>
</template>
