// The list of what must work, as the core sends it. See core/src/plan.

import { value } from '../steps/field'
import { text } from '../text'
import type { Message, Step } from '../types'

export const PLAN = 'plan'
export type Is = 'works' | 'broken' | 'unclear'

export interface Saw {
  what: string
  is: Is
  before: string
  after: string
  note: string | null
}

export interface Point {
  text: string
  own: string | null
  is: Is | null
  saw: Saw[]
  why: string | null
}

/** What stands in it may be from another version of Prometheus. */
export function pointsOf(s: Step): Point[] {
  const points = value(s, 'points')
  if (!Array.isArray(points)) return []
  return points.filter((p): p is Point => typeof p?.text === 'string').map((p) => ({ text: p.text, own: p.own ?? null, is: p.is ?? null, saw: Array.isArray(p.saw) ? p.saw : [], why: p.why ?? null }))
}

export const planOf = (m: Message): Step | null => m.steps.findLast((s) => s.tool === PLAN && s.state === 'done') ?? null
export const wordsOf = (p: Point): string => (p.own && text.plan.own[p.own]) || p.text
export const count = (points: Point[], is: Is): number => points.filter((p) => p.is === is).length
