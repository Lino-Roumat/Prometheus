import { call } from '../host'
import { putBack } from './drafts'

// One desktop setup dialog. A late cancellation must never clear a newer request.
let saved: string | null = null
let pending = Promise.resolve()

export async function restoreSetup(restart?: string) {
  saved = await call<string | null>('repo_request')
  if (!saved) return
  if (restart !== undefined && saved !== restart) await discardSetup()
  else putBack({ new: saved })
}

export function saveSetup(words: string | null) {
  saved = words
  const write = pending.then(() => call('repo_request', { words }))
  pending = write.then(() => {}, () => {})
  return write
}

/** Never persist an unrelated replacement as a GitHub setup request. */
export function discardSetup(expected?: string) {
  if (saved !== null && (expected === undefined || expected === saved)) return saveSetup(null)
  return Promise.resolve()
}
