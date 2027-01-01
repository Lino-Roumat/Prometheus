import { field, value, type Kind } from '../steps/field'
import { text } from '../text'
import type { Step } from '../types'

const t = text.play

/** The tool with which a model offers what it made, see core/src/agent/show.rs. */
export const SHOW = 'show_app'

/** Only a local, offline HTML Play card has a phone preview. The core verifies it again. */
export function mobilePlay(s: Step): boolean {
  const page = field(s, 'page')
  return s.tool === SHOW && s.state === 'done' && !!page && /\.html?$/i.test(page)
    && !page.includes('://') && !field(s, 'command') && value(s, 'internet') !== true && value(s, 'typed') !== true
}

export const nameOf = (s: Step) => field(s, 'name') ?? ''

/** The apps of an answer. One that was offered twice counts as it was offered last. */
export function appsIn(steps: Step[]): Step[] {
  const all = new Map(steps.filter((s) => s.tool === SHOW && s.state === 'done').map((s) => [mobilePlay(s) ? 'page:' + field(s, 'page') : 'app:' + nameOf(s).toLowerCase(), s]))
  return [...all.values()]
}

export const playKinds: Record<string, Kind> = {
  [SHOW]: { mood: 'build', icon: 'play', now: () => t.making, line: (s) => (s.state === 'done' ? (value(s, 'incomplete') ? t.preview : t.made)(nameOf(s)) : value(s, 'trouble') ? t.notYet(nameOf(s)) : t.notMade), more: (s) => field(s, 'command') },
}
