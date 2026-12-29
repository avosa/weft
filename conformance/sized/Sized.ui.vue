<script setup lang="ts">
// Letters that have to be a share of something the caller sized: the initials on a disc as wide
// as the face it stands in for. The scale cannot answer this one, because the size is the
// caller's, so the token is taken at a size the component works out — and everything else about
// the type, the family and the weight and the spacing, stays the scale's.
const props = withDefaults(defineProps<{ letters: string; size?: Length }>(), { size: space.md })
</script>

<template>
  <ZStack align="center" :width="given(size)" :height="given(size)">
    <Text :type="type.body.at(size * 0.4)" :foreground="color.ink">{{ letters }}</Text>
  </ZStack>
</template>
