<script setup lang="ts">
const props = defineProps<{ title: string; note: string; url: string; shown: boolean }>()
const emit = defineEmits<{ pick: [] }>()
</script>

<template>
  <Scroll :spacing="space.md" :padding="space.lg" :background="color.surface" width="fill">
    <HStack :spacing="space.sm" align="center">
      <Image :url="url" fit="cover" :aspect="1.78" :radius="radius.md" a11y-hidden />
      <VStack :spacing="space.xs" width="max(320)">
        <Text :type="type.headline" :foreground="color.ink" :line-limit="1">{{ title }}</Text>
        <Text :type="type.body" :foreground="color.inkMuted" :opacity="0.8">{{ note }}</Text>
      </VStack>
      <Image name="star" fit="fit" a11y-hidden />
      <Spacer />
      <Button a11y-label="Pick" a11y-hint="Shows the detail" @tap="emit('pick')">
        <Text :type="type.body" :foreground="color.accent">Pick</Text>
      </Button>
    </HStack>
    <Divider />
    <ZStack align="center" width="fixed(120)">
      <Text v-if="shown" :type="type.body" :foreground="color.ink">shown</Text>
      <Text v-else :type="type.body" :foreground="color.inkMuted">hidden</Text>
    </ZStack>
  </Scroll>
</template>
