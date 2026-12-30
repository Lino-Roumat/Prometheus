import type { Message } from '../types'
import { text } from '../text'

type Answer = Pick<Message, 'place' | 'role' | 'usage' | 'state'>

export function credits(n?: number | null) {
  if (n == null || !Number.isSafeInteger(n) || n < 0) return text.usage.unknownPrice
  return text.usage.credits((n / 1e9).toLocaleString(undefined, { maximumFractionDigits: 9 }))
}

// Only the visible conversation. Other versions and deleted answers aren't a billing record.
export function chatPrice(messages: Answer[]) {
  let total = 0
  for (const m of messages) {
    if (m.role !== 'assistant' || m.place !== 'cloud') continue
    const n = m.usage?.creditNanos
    if (m.state !== 'done' || n == null || n < 0 || !Number.isSafeInteger(n)) return text.usage.unknownPrice
    total += n
  }
  return credits(total)
}
