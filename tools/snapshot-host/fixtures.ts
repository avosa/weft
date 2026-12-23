// The props each example component is rendered with, and the brand components it reaches for.
//
// Weft can invent a string or a number, but not a model or a brand component: those belong to the
// application, which is exactly the boundary the adapters draw. This file is the application.
import { h } from 'vue'

export const props: Record<string, Record<string, unknown>> = {
  ChatList: {
    rows: [
      {
        id: 'c1',
        name: 'Ada Lovelace',
        preview: 'The engine weaves algebraic patterns.',
        time: '09:14',
        avatarUrl: 'https://example.test/ada.png',
      },
    ],
    unread: false,
  },
  ConversationRow: {
    conversation: {
      id: 'c1',
      name: 'Ada Lovelace',
      preview: 'The engine weaves algebraic patterns, as the loom weaves flowers and leaves.',
      time: '09:14',
      avatarUrl: 'https://example.test/ada.png',
    },
    unread: true,
  },
  ChatShell: {
    title: 'Chats',
    detail: 'Pick a conversation, or start a new one.',
  },
  EmptyChat: {
    title: 'No conversations yet',
    detail: 'Start one and it shows up here.',
    action: 'Start a conversation',
  },
}

/** A stand-in for each brand component, so a render is about Weft's output and not about theirs. */
export const components = {
  ChatAvatar: {
    name: 'ChatAvatar',
    props: { url: { type: String, default: '' }, size: { type: String, default: 'medium' } },
    setup: (props: { url: string; size: string }) => () =>
      h('img', { class: 'chat-avatar', src: props.url, 'data-size': props.size }),
  },
  UnreadDot: {
    name: 'UnreadDot',
    setup: () => () => h('span', { class: 'unread-dot' }),
  },
}
