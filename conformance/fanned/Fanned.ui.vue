<script setup lang="ts">
// A card with two more fanned behind it, which is how a count of something reads as several
// rather than as one. Turned and nudged once and left there: arrangement, not animation.
defineOptions({ fixedLayout: true })
const props = defineProps<{ count: string }>()
</script>

<template>
  <ZStack :width="88" :height="88">
    <ZStack
      :width="88"
      :height="88"
      :background="color.surfaceRaised"
      :radius="radius.lg"
      :rotation="-9"
      :nudge-x="-10"
      :nudge-y="-6"
    >
      <Spacer />
    </ZStack>
    <Text
      :type="type.headline"
      :foreground="color.onAccent"
      digits="lined"
      :width="88"
      :height="88"
      :background="color.accent"
      :radius="radius.lg"
      :shadow="color.accent"
      :shadow-radius="11"
    >{{ count }}</Text>
  </ZStack>
</template>
