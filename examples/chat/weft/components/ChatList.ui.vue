<script setup lang="ts">
// A list of conversations, built from the row component beside it.
import type { Conversation } from '@chat/models'

const props = defineProps<{ rows: Conversation[]; unread: boolean }>()
const emit = defineEmits<{ open: [id: string] }>()
</script>

<template>
  <List
    :spacing="{ compact: space.xs, expanded: space.sm }"
    :background="color.surface"
    width="fill"
  >
    <ConversationRow
      v-for="row in rows"
      :key="row.id"
      :conversation="row"
      :unread="unread"
      @open="emit('open', row.id)"
    />
  </List>
</template>
