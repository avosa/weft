<script setup lang="ts">
const props = defineProps<{ names: string[] }>()
const emit = defineEmits<{ pick: [string] }>()
</script>

<template>
  <Grid :columns="4" :spacing="space.xs" max-width="fill">
    <Button v-for="name in names" :key="name" :a11y-label="name" @tap="emit('pick', name)">
      <Text :type="type.body" :foreground="color.ink">{{ name }}</Text>
    </Button>
  </Grid>
</template>
