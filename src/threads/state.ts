// What can be done with branches, and who gave a job.

import { call } from '../host'
import { attempt, refreshChats, seen, show, type State } from '../store'
import type { Chat, Message, OpenChat } from '../types'

/** A new chat with everything up to this answer. */
export async function branch(messageId: string) {
  const open = await attempt(call<OpenChat>('branch', { id: messageId }))
  if (!open) return
  show(open)
  await refreshChats()
}

/** The chat that gave the job a message belongs to, while that exists. Jobs from before 1.43 don't say, and most of
 *  those came from the chat that began the thread. */
export function giverOf(s: State, m: Message): Chat | undefined {
  const all = seen(m.chatId)?.messages ?? []
  const job = m.writtenBy === 'job' ? m : all.slice(0, all.findIndex((x) => x.id === m.id)).findLast((x) => x.writtenBy === 'job')
  const id = job?.givenBy ?? s.chats.find((c) => c.id === m.chatId)?.parent
  return s.chats.find((c) => c.id === id)
}
