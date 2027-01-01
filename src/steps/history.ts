import { PLAN } from '../plan/points'
import { asItIsNow, buildPlan, onlyTicks } from '../agent/ToDo'
import { ASK } from '../cards/shapes'
import { stillOpen } from '../cards/state'
import type { Message, Step } from '../types'
import { kindOf } from './kinds'
import { isPass } from './max'
import { thoughtsIn, told, type Thought } from './say'

export const ended = (s: Step) => s.state !== 'running'

interface Part {
  /** The place of its first step. What was thought after the last step has the place of the next one. */
  at: number
  thought?: Thought[]
  said?: string
  steps: Step[]
  /** What was thought and written in a pass of Max that is over. There are many, so each opens under its line. */
  wrote?: Thought[]
}

/** Everything in the order it happened. Steps of the same kind that follow each other are one, as long as there were no words between them. */
export function historyOf(m: Message, lastAnswer: boolean, busy: boolean, asked: boolean, from: number | null, continued = false) {
  const body = told(m)
  const said = body.before
  const thoughts = thoughtsIn(m)
  // Remove only the active thought, before Max can tuck it inside a completed pass.
  if (from !== null) {
    const past = thoughts.get(m.steps.length)?.filter(th => th.from < from)
    if (past?.length) thoughts.set(m.steps.length, past)
    else thoughts.delete(m.steps.length)
  }
  const out: Part[] = []
  /** Puts what was thought before this place where it belongs, and gives back what stands there on its own. */
  const alone = (at: number) => {
    const [thought, before] = [thoughts.get(at), m.steps[at - 1]]
    const previous = out.at(-1)
    if (!thought || !before || !isPass(before) || !ended(before) || previous?.steps.at(-1) !== before) return thought
    previous.wrote = thought
  }
  asItIsNow(m.steps).forEach((s, at) => {
    const words = { thought: alone(at), said: continued && at === body.intro ? body.answer : said.get(at) }
    const quiet = !words.thought && !words.said
    // one that asks has a card of its own, and so has the list of steps
    const apart = s.state === 'waiting' || s.state === 'asking' || onlyTicks(s) || (s.tool === ASK && stillOpen(m, s, lastAnswer, busy))
    const last = out.at(-1)?.steps
    const joins = quiet && last?.[0]?.tool === s.tool && kindOf(s).together && s.state === 'done' && last[0].state === 'done'
    if (apart && quiet) return
    if (joins) last.push(s)
    else out.push({ at, ...words, steps: apart ? [] : [s] })
  })
  const thought = alone(m.steps.length)
  if (thought) out.push({ at: m.steps.length, thought, steps: [] })
  const parts = out.map(p => ({ ...p, steps: p.steps.filter(ended) }))
  // The checklist determines scope first. Present the paired work plan above it without
  // moving text or thoughts, or changing the saved event offsets.
  const work = parts.findIndex(p => p.steps[0] && buildPlan(p.steps[0]))
  if (work > 0 && parts[work - 1]?.steps[0]?.tool === PLAN) {
    const pair = parts.slice(work - 1, work + 1)
    if (pair.every(p => !p.said && !p.thought)) parts.splice(work - 1, 2, ...pair.reverse())
  }
  const count = parts.reduce((n, p) => n + p.steps.length + (p.thought?.length ?? 0) + Number(!!p.said), Number(asked) + Number(!!m.without.length))
  const running = m.steps.filter(s => !ended(s) && (kindOf(s).doing || (from !== null && isPass(s))))
  return { parts, count, running }
}

// During a streamed continuation only its newest record changes. Avoid rescanning
// every completed step for each token; a refreshed record gets a new identity.
const previous = new WeakMap<Message, { skill: boolean; work: ReturnType<typeof historyOf> }>()
export function previousHistory(m: Message, skill: boolean) {
  const cached = previous.get(m)
  if (cached?.skill === skill) return cached.work
  const work = historyOf(m, false, false, skill, null, true)
  previous.set(m, { skill, work })
  return work
}
