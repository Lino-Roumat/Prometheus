import { useSyncExternalStore } from 'react'
import type { Checkpoints } from './checkpoints'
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

/** The words of all of them. */
export const unsentWords = (): Record<string, string> => Object.fromEntries([...drafts].filter(([, d]) => d.words.trim()).map(([id, d]) => [id, d.words]))

export function putBack(words: Record<string, string>, files: Record<string, FileInfo[]> = {}) {
  for (const id of new Set([...Object.keys(words), ...Object.keys(files)])) {
    drafts.set(id, { words: words[id] ?? '', files: files[id] ?? [] })
  }
}

const listeners = new Set<() => void>()
export function useDraft(id: string) {
  return useSyncExternalStore(watch => {
    listeners.add(watch)
    return () => { listeners.delete(watch) }
  }, () => drafts.get(id) ?? EMPTY)
}

let writer: Checkpoints | undefined
export function setCheckpoints(next?: Checkpoints) {
  writer = next
}

/** Saves what was typed last, before Prometheus closes. */
export const flushDrafts = async () => writer?.flush()

const pending = new Map<string, Draft>()
function checkpoint(id: string, begin = false) {
  if (!writer) return
  const sent = pending.get(id)
  const { words, files } = drafts.get(id) ?? EMPTY
  const ids = files.map(f => f.id)
  const remaining = sent ? ids.filter(key => !sent.files.some(f => f.id === key)) : []
  writer.change(id, { words, ...(ids.length && { ids }), ...(sent && { after: wordsLeft(id, sent), begin }),
    ...(remaining.length && { remaining }) })
  if (!words && !sent) void writer.flush()
}

export function forgetDraft(id: string) {
  if (drafts.has(id)) changeDraft(id, () => EMPTY)
}

let revision = 0
/** The words that are being sent from a box, for as long as what is typed there only comes behind them. */
const sending = new Map<string, string>()

export function changeDraft(id: string, update: (d: Draft) => Draft) {
  const previous = drafts.get(id) ?? EMPTY
  const next = update(previous)
  const sent = sending.get(id)
  if (sent !== undefined && !next.words.startsWith(sent)) sending.delete(id)
  if (next.words || next.files.length || next.skill) drafts.set(id, { ...next, revision: next.words === previous.words ? previous.revision : ++revision })
  else drafts.delete(id)
  if (next.words !== previous.words || next.files !== previous.files) checkpoint(id)
  listeners.forEach(watch => watch())
}

/** Sends the words of a box. Until that is done they are still in it, and the person may write on behind them. */
export async function whileSending<T>(id: string, sent: Draft, work: () => Promise<T>): Promise<T> {
  sending.set(id, sent.words)
  pending.set(id, sent)
  try {
    checkpoint(id, true)
    if (writer) await writer.flush()
    return await work()
  } finally {
    sending.delete(id)
    pending.delete(id)
    checkpoint(id)
    if (writer) await writer.flush()
  }
}

/** What is left in the box once these words are sent: only what the person wrote since. */
export function wordsLeft(id: string, sent: Draft): string {
  const current = drafts.get(id) ?? EMPTY
  if (current.words === sent.words && current.revision === sent.revision) return ''
  // words that were typed anew stay, even when they begin like the ones before
  return sent.words && sending.get(id) === sent.words ? current.words.slice(sent.words.length).trimStart() : current.words
}

/** A send owns only the words and attachments in its snapshot. A first turn
 * moves any new text to the chat before its composer mounts. */
export function accepted(id: string, sent: Draft, chat: string) {
  const current = drafts.get(id)
  // The core may already have moved a partial follow-up before the person erased it.
  if (chat !== id && !drafts.has(chat)) writer?.change(chat, { words: '' })
  if (!current) return
  const files = current.files.filter(file => !sent.files.some(old => old.id === file.id))
  const next = { words: wordsLeft(id, sent), files, skill: current.skill === sent.skill ? undefined : current.skill }
  if (chat !== id && !drafts.has(chat)) {
    changeDraft(id, () => EMPTY)
    changeDraft(chat, () => next)
    return
  }
  changeDraft(id, () => next)
}

/** A refresh can add and delete conversations at once, including changes from a phone. */
export function forgetRemoved(before: { id: string }[], after?: { id: string }[], projects = false) {
  if (!after || after === before || !drafts.size) return
  const kept = new Set(after.map(item => item.id))
  for (const { id } of before) {
    if (kept.has(id)) continue
    forgetDraft(id)
    if (projects) forgetDraft(`new:${id}`)
  }
}
