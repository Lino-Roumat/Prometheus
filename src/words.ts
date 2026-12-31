import type { CoreEvent, Message, OpenChat, Step, Words } from './types'

/** A chat can leave the screen and come back while the same thought is still arriving. */
const starts = new Map<string, number>()
export const thoughtStart = (id: string) => starts.get(id)

export function timeThought(e: CoreEvent) {
  if (e.type === 'back') starts.clear()
  if (e.type === 'thoughts' || e.type === 'finished') starts.delete(e.messageId)
  if (e.type === 'words' && e.thinking && !starts.has(e.messageId)) starts.set(e.messageId, Date.now())
}

/** Adds the words that just arrived. Returns null when some were missed, so the chat must be read again. */
export function addWords(m: Message, w: Words): Message | null {
  if (w.bodyAt > m.body.length || w.thinkingAt > m.thinking.length) return null
  // words that are already there are not added twice
  const body = m.body.slice(0, w.bodyAt) + w.body
  const thinking = m.thinking.slice(0, w.thinkingAt) + w.thinking
  return {
    ...m,
    state: 'running',
    body: body.length > m.body.length ? body : m.body,
    thinking: thinking.length > m.thinking.length ? thinking : m.thinking,
    thinkingMs: w.thinkingMs ?? m.thinkingMs,
  }
}

/** Puts in a step that began, went on or ended. Returns null when words before it were missed. */
export function putStep(m: Message, step: Step): Message | null {
  if (step.bodyAt > m.body.length) return null
  const known = m.steps.some((s) => s.id === step.id)
  return { ...m, state: 'running', steps: known ? m.steps.map((s) => (s.id === step.id ? step : s)) : [...m.steps, step] }
}

/** Adds to the page that is being written into a file. Returns null when some of it was missed. */
export function addToPage(open: OpenChat, { path, at, text }: Extract<CoreEvent, { type: 'page' }>): OpenChat | null {
  const known = open.running?.page?.path === path ? open.running.page.text : ''
  if (!open.running || at > known.length) return null
  // a chat that was read just now can hold it already
  const now = known.startsWith(text, at) ? known : known.slice(0, at) + text
  return { ...open, running: { ...open.running, page: { path, text: now } } }
}
