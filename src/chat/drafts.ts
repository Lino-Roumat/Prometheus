import { useSyncExternalStore } from 'react'
import type { FileInfo } from '../types'

export interface Draft {
  words: string
  revision?: number
  files: FileInfo[]
  /** The step with a new skill that is tried before it is saved. */
  skill?: string
}

/** What was typed in each chat and not sent yet. */
export const drafts = new Map<string, Draft>()
export const EMPTY: Draft = { words: '', files: [] }

/** The words of all of them. Files that were not sent are thrown away when Prometheus closes. */
export const unsentWords = (): Record<string, string> => Object.fromEntries([...drafts].filter(([, d]) => d.words.trim()).map(([id, d]) => [id, d.words]))

export function putBack(words: Record<string, string>) {
  for (const [id, w] of Object.entries(words)) drafts.set(id, { words: w, files: [] })
}

const listeners = new Set<() => void>()
export function useDraft(id: string) {
  return useSyncExternalStore(watch => {
    listeners.add(watch)
    return () => { listeners.delete(watch) }
  }, () => drafts.get(id) ?? EMPTY)
}

let revision = 0
export function changeDraft(id: string, update: (d: Draft) => Draft) {
  const previous = drafts.get(id) ?? EMPTY
  const next = update(previous)
  if (next.words || next.files.length || next.skill) drafts.set(id, { ...next, revision: next.words === previous.words ? previous.revision : ++revision })
  else drafts.delete(id)
  listeners.forEach(watch => watch())
}

/** A send owns only the words and attachments in its snapshot. A first turn
 * moves any new text to the chat before its composer mounts. */
export function accepted(id: string, sent: Draft, chat: string) {
  const current = drafts.get(id)
  if (!current) return
  const files = current.files.filter(file => !sent.files.some(old => old.id === file.id))
  const next = { words: current.revision === sent.revision && current.words === sent.words ? '' : current.words, files,
    skill: current.skill === sent.skill ? undefined : current.skill }
  if (chat !== id && !drafts.has(chat)) {
    changeDraft(id, () => EMPTY)
    changeDraft(chat, () => next)
    return
  }
  changeDraft(id, () => next)
}
