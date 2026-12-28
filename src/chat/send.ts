import { call } from '../host'
import { chosenEffort, webOn } from '../chosen'
import { answered, get, refreshChats } from '../store'
import type { Model, OpenChat } from '../types'

/** Sends a question and shows the chat it is in, which it returns. Fails when nothing was sent. */
export async function send(q: { desktopDraft?: string; chatId?: string; projectId?: string; main?: boolean; text: string; files?: string[]; skill?: string; model: Model }, accepted?: (id: string) => void): Promise<OpenChat> {
  const open = await call<OpenChat>('ask', {
    ...(q.desktopDraft && { desktopDraft: q.desktopDraft }),
    chatId: q.chatId ?? null, projectId: q.projectId ?? null, main: !!q.main, text: q.text, files: q.files ?? [], skillDraft: q.skill ?? null, model: q.model.key, effort: chosenEffort(get()), web: webOn(get()),
  })
  accepted?.(open.chat.id)
  answered(open)
  void refreshChats()
  return open
}
