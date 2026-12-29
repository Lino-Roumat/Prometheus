// Two or three conversations side by side. The one in use is the open chat for the rest of the app: the list of
// chats, the title and the sidebar on the right follow it.

import { onPhone } from '../phone/on'
import { get, leave, onScreen, openChat, reach, seen, set, take, type State } from '../store'
import type { Chat } from '../types'

/** More would leave too little room for each. */
export const MOST = 3

/** The person turns to a conversation that is on the screen. */
export function turnTo(id: string) {
  const open = seen(id)
  if (open && get().open?.chat.id !== id) set({ open })
}

/** Whether there is something to open this chat beside, and room for it. A phone has none. */
export function canOpenBeside(s: State, chat: Chat): boolean {
  if (onPhone) return false
  const all = s.view === 'chat' ? onScreen() : []
  return all.length > 0 && all.length < MOST && !all.some((o) => o.chat.id === chat.id)
}

/** Opens a chat to the right of the one in use. */
export async function openBeside(id: string) {
  if (!onScreen().length || seen(id)) return openChat(id)
  if (onScreen().length >= MOST) return
  await reach(id, (open) => {
    const all = onScreen()
    const at = all.findIndex((o) => o.chat.id === get().open?.chat.id)
    const left = at < 0 ? all.length : at + 1
    take(open, { opening: false, open, view: 'chat', projectId: null, split: [...all.slice(0, left), open, ...all.slice(left)] })
  })
}

/** Takes a conversation off the split screen. It goes on where it is. */
export const closeBeside = (id: string) => leave((o) => o.chat.id === id)
