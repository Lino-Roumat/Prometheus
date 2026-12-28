// What a model says between its steps, such as "Let me look at the file". Short words like that are shown
// among the steps, so the answer itself stays clean. Anything longer may be part of the answer and stays there.
// What it thought always stands among them, in front of the step it led to.

import { ASK } from '../cards/shapes'
import type { Message, Step } from '../types'

const SHORT = 300

export interface Told {
  /** What was said before the step at this place. */
  before: Map<number, string>
  /** The answer without it. */
  answer: string
  /** Where the words begin in it that were written after Prometheus tried what was made until then. */
  tried: number[]
}

const read = new WeakMap<Message, Told>()

/** Works on one message, which is a new object whenever something in it changes. */
export function told(m: Message): Told {
  let t = read.get(m)
  if (!t) read.set(m, (t = split(m.body, m.steps)))
  return t
}

/** Steps of one round were asked for together, so all that comes before them stands in front of the first. */
const begins = (steps: Step[], n: number) => n === 0 || steps[n - 1]!.round !== steps[n]!.round

/** What was thought before the step at each place. After the last step, the place is the number of steps. */
export function thoughtsIn({ thinking, steps }: Message): Map<number, string> {
  const out = new Map<number, string>()
  let from = 0
  const put = (n: number, to?: number) => {
    const words = thinking.slice(from, to).trim()
    if (words) out.set(n, words)
  }
  steps.forEach((s, n) => {
    if (!begins(steps, n)) return
    put(n, s.thinkingAt)
    from = Math.max(from, s.thinkingAt)
  })
  put(steps.length)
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
const afterTheEnd = (body: string, s: Step, last: Step) => itself(s) && s.round === last.round && !body.slice(s.bodyAt).trim()

function split(body: string, steps: Step[]): Told {
  const before = new Map<number, string>()
  const kept: string[] = []
  const tried: number[] = []
  let from = 0
  steps.forEach((s, n) => {
    if (!begins(steps, n) || afterTheEnd(body, s, steps.at(-1)!)) return
    const words = body.slice(from, s.bodyAt).trim()
    from = Math.max(from, s.bodyAt)
    if (words && words.length <= SHORT && !words.includes('```') && !leadsToEnd(body, steps, n)) before.set(n, words)
    else if (words) kept.push(words)
    if (itself(s)) tried.push(kept.join('\n\n').length)
  })
  const rest = body.slice(from)
  if (!steps.length) return { before, answer: body, tried }
  if (rest.trim()) kept.push(rest.trimStart())
  return { before, answer: kept.join('\n\n'), tried }
}
