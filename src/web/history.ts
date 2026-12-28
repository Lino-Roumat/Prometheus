import type { Message, WebSource } from '../types'
import { lookedUp, pages } from './sources'

const none: WebSource[] = []
interface Index { all: WebSource[]; through: Map<string, WebSource[]> }
const indexes = new WeakMap<Message[], Index>()
const turns = new WeakMap<Message, { before: WebSource[]; after: WebSource[] }>()

/** Reuse unchanged prefixes while an answer streams. A regenerated message can
 * have the same citation numbers but entirely different URLs and titles. */
export function available(messages: Message[], through?: string): WebSource[] {
  let index = indexes.get(messages)
  if (!index) {
    index = { all: none, through: new Map() }
    for (const m of messages) {
      const before = index.all
      const cached = turns.get(m)
      if (cached?.before === before) index.all = cached.after
      else {
        const own = lookedUp(m)
        if (own.length) index.all = pages([{ what: '', sources: before }, ...own])
        turns.set(m, { before, after: index.all })
      }
      index.through.set(m.id, index.all)
    }
    indexes.set(messages, index)
  }
  return through === undefined ? index.all : index.through.get(through) ?? none
}
