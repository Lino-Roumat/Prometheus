import { text } from '../text'
import type { Message } from '../types'

/** A continued answer may have the same limits on each saved part. Keep the
 * first occurrence of every actual warning, without dropping other notices. */
export function filesWarnings(records: readonly Pick<Message, 'filesLeft'>[]) {
  const seen = new Set<string>()
  return records.map(m => (m.filesLeft ? text.projects.leftParts(m.filesLeft) : []).filter(words => {
    if (seen.has(words)) return false
    seen.add(words)
    return true
  }).join(' '))
}
