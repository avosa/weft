<script setup lang="ts">
// A way out of an account, which says on the way whether to clear what this device kept.
const props = defineProps<{ title: string }>()
const emit = defineEmits<{ leave: [purgeLocal: boolean] }>()
</script>

<template>
  <VStack :spacing="space.md" :padding="space.lg">
    <Text :type="type.headline" :foreground="color.ink">{{ title }}</Text>
    <Button a11y-label="Leave and clear" @tap="emit('leave', true)">
      <Text :type="type.body" :foreground="color.accent">Leave and clear</Text>
    </Button>
    <Button a11y-label="Leave" @tap="emit('leave', false)">
      <Text :type="type.body" :foreground="color.inkMuted">Leave</Text>
    </Button>
  </VStack>
</template>
