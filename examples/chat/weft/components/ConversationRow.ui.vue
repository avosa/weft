<script setup lang="ts">
import type { Conversation } from '@chat/models'

const props = defineProps<{ conversation: Conversation; unread: boolean }>()
const emit = defineEmits<{ open: [id: string] }>()
</script>

<template>
  <Button :a11y-label="conversation.name" a11y-merge @tap="emit('open', conversation.id)">
    <HStack
      :spacing="{ compact: space.md, expanded: space.lg }"
      :padding="{ compact: space.md, expanded: space.lg }"
      :background="color.surface"
      :radius="radius.md"
      :border="color.separator"
      width="fill"
    >
      <Avatar :url="conversation.avatarUrl" size="medium" />
      <VStack :spacing="space.xs" width="fill">
        <HStack :spacing="space.sm" width="fill">
          <Text :type="type.headline" :foreground="color.ink">{{ conversation.name }}</Text>
          <Spacer />
          <Text :type="type.footnote" :foreground="color.inkMuted">{{ conversation.time }}</Text>
        </HStack>
        <Text :type="type.body" :foreground="color.inkMuted" :line-limit="{ compact: 1, expanded: 2 }">
          {{ conversation.preview }}
        </Text>
      </VStack>
      <UnreadDot v-if="unread" :a11y-label="'Unread'" />
    </HStack>
  </Button>
</template>
