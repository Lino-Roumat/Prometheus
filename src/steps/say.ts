// What a model says between its steps, such as "Let me look at the file". Short words like that are shown
// among the steps, so the answer itself stays clean. Anything longer may be part of the answer and stays there.
// What it thought always stands among them, in front of the step it led to.

import { ASK } from '../cards/shapes'
import { unconfirmedReply } from '../github/report'
import type { Message, Step } from '../types'

const SHORT = 300
// Be conservative: links, source marks and formatted text belong in the normal
// Markdown renderer, even if they are as short as "www.example.com" or "【1】".
const plainLead = (words: string) => /^[\p{L}\p{M}\p{N} ,.!?;:'"’‘“”…—–()-]+$/u.test(words)
  && !/\bwww\.|^(?:-\s|\d+[.)]\s|---+$)/i.test(words)

export interface Told {
  /** What was said before the step at this place. */
  before: Map<number, string>
  /** A short, plain introduction to the final question card. It can move to that step once answered. */
  intro?: number
  /** The answer without it. */
  answer: string
  /** Where the words begin in it that were written after Prometheus tried what was made until then. */
  tried: number[]
}

const read = new WeakMap<Message, Told>()

/** Works on one message, which is a new object whenever something in it changes. */
export function told(m: Message): Told {
  let t = read.get(m)
  if (!t) {
    t = split(m.body, m.steps)
    // An unsupported delivery claim is not ordinary narration: even a short
    // introduction must stay in the guarded, explicitly unconfirmed body.
    if (t.intro !== undefined && unconfirmedReply(m.steps, t.answer, false)) delete t.intro
    read.set(m, t)
  }
  return t
}

/** Steps of one round were asked for together, so all that comes before them stands in front of the first. */
const begins = (steps: Step[], n: number) => n === 0 || steps[n - 1]!.round !== steps[n]!.round

export interface Thought { from: number; words: string; ms?: number }

/** Times and step positions both use offsets in the original, untrimmed text. Old chats have only step positions. */
export function thoughtsIn({ thinking, steps, thoughtTimes = [] }: Message): Map<number, Thought[]> {
  const out = new Map<number, Thought[]>()
  let from = 0
  let next = 0
  const put = (n: number, to: number) => {
    const list: Thought[] = []
    const add = (end: number, ms?: number) => {
      if (end <= from) return
      const words = thinking.slice(from, end).trim()
      if (words) list.push({ from, words, ms })
      from = end
    }
    while (next < thoughtTimes.length && thoughtTimes[next]![0] <= to) {
      const [end, ms] = thoughtTimes[next++]!
      add(end, ms)
    }
    add(to)
    if (list.length) out.set(n, list)
  }
  steps.forEach((s, n) => {
    if (begins(steps, n)) put(n, Math.min(s.thinkingAt, thinking.length))
  })
  put(steps.length, thinking.length)
  return out
}

/** Words that lead to a question for the person, which is the end of an answer, belong to it. */
function leadsToEnd(body: string, steps: Step[], n: number) {
  const here = steps.filter((s) => s.round === steps[n]!.round)
  return here.some((s) => s.tool === ASK) && here.at(-1) === steps.at(-1) && !body.slice(steps[n]!.bodyAt).trim()
}

/** Prometheus did this by itself, when the model thought that it was done. */
const itself = (s: Step) => (s.shown as { itself?: unknown } | null)?.itself === true
/** It tried out what was made after the last word, and all was well. So those words are still the last. */
const afterTheEnd = (body: string, steps: Step[], n: number) => steps.slice(n).every(itself) && !body.slice(steps[n]!.bodyAt).trim()

function split(body: string, steps: Step[]): Told {
  const before = new Map<number, string>()
  const kept: string[] = []
  const tried: number[] = []
  let intro: number | undefined
  let from = 0
  steps.forEach((s, n) => {
    if (!begins(steps, n) || afterTheEnd(body, steps, n)) return
    const words = body.slice(from, s.bodyAt).trim()
    from = Math.max(from, s.bodyAt)
    if (words) {
      const short = words.length <= SHORT && !words.includes('```')
      if (short && !leadsToEnd(body, steps, n)) before.set(n, words)
      else {
        // Leave rich content (links, code, sources and Crafts) in AnswerBody.
        if (short && !kept.length && plainLead(words)) intro = n
        kept.push(words)
      }
    }
    if (itself(s)) tried.push(kept.join('\n\n').length)
  })
  const rest = body.slice(from)
  if (!steps.length) return { before, answer: body, tried }
  if (rest.trim()) kept.push(rest.trimStart())
  return { before, answer: kept.join('\n\n'), tried, intro }
}
