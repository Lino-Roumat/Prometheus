import type { ReactNode } from 'react'
import type { Step } from '../types'
import type { IconName } from '../ui/Icon'
import type { Mood } from '../ui/Nano'
import { text } from '../text'

/** How the steps of one tool look. */
export interface Kind {
  /** Nano while it runs, and the words beside it. */
  mood: Mood | ((s: Step) => Mood)
  now: (s: Step) => string
  /** What stands in front of its line. */
  icon: IconName | ((s: Step) => IconName)
  /** The line under Nano while it runs, when it can say more than `now`. */
  doing?: (s: Step) => string
  /** The line once it has ended. */
  line: (s: Step) => string
  /** One line for several of them in a row, such as "Read 6 files". Without it each keeps its own. */
  together?: (steps: Step[]) => string
  /** What opens under the line. Null when there is nothing more to show. */
  more?: (s: Step) => ReactNode
}

/** What a step shows comes from its tool, and may be from an older Prometheus. */
export const value = (s: Step, name: string): unknown => (s.shown as Record<string, unknown> | null)?.[name]

export const moodOf = (k: Kind, s: Step): Mood => (value(s, 'waits') ? 'wait' : value(s, 'copying') ? 'save' : typeof k.mood === 'string' ? k.mood : k.mood(s))
export const iconOf = (k: Kind, s: Step): IconName => (typeof k.icon === 'string' ? k.icon : k.icon(s))

/** What a step says before it changes the project: that it waits for another chat, or saves a copy first. */
export const beforeChange = (s: Step): string | null => (value(s, 'waits') ? text.agent.steps.waits : value(s, 'copying') ? text.agent.steps.copying : null)

export const lines = (s: Step, name: string): string[] => {
  const all = value(s, name)
  return Array.isArray(all) ? all.filter((w) => typeof w === 'string') : []
}

export function field(s: Step, name: string): string | null {
  const v = value(s, name)
  return typeof v === 'string' && v ? v : null
}
