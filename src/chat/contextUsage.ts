import type { Message, Usage } from '../types'
import { text } from '../text'

type Answer = Pick<Message, 'role' | 'model' | 'usage'>
type Conversation<M extends Answer> = { chat: { id: string }; messages: M[] }

function measured(u: Usage | null): u is Usage & { limit: number } {
  return !!u && Number.isSafeInteger(u.context) && u.context >= 0
    && u.limit != null && Number.isSafeInteger(u.limit) && u.limit > 0
}

/** Both the composer and the card describe exactly the counts saved with the answer. */
export function contextUsed(u: Usage | null) {
  if (!measured(u)) return null
  const share = u.context / u.limit
  return { used: text.usage.amount(u.context, u.inputGuessed || u.outputGuessed), limit: u.limit, share, full: share > .8 }
}

/** Compare the chosen model *after* finding the last measured answer; never search back for a matching model. */
export function latestMeasuredAnswer<M extends Answer>(open: Conversation<M> | null, chatId?: string, model?: string) {
  if (!chatId || !model || open?.chat.id !== chatId) return null
  for (let n = open.messages.length - 1; n >= 0; n--) {
    const m = open.messages[n]!
    if (m.role === 'assistant' && measured(m.usage)) return m.model === model ? m : null
  }
  return null
}
