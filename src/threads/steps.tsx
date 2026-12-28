import { field, value, type Kind } from '../steps/field'
import type { Step } from '../types'
import { text } from '../text'
import { givenIn } from './ThreadsCard'

const t = text.threads.steps

/** The conversations it found something in. */
function names(s: Step): string[] {
  const all = value(s, 'names')
  return Array.isArray(all) ? all.map(String) : []
}

/** How sharing out work and looking in another conversation look, by the name of the tool. */
export const threadKinds: Record<string, Kind> = {
  start_threads: {
    mood: 'threads',
    icon: 'threads',
    now: () => t.giving,
    line: (s) => (s.state === 'done' ? t.gave(givenIn(s).length) : s.state === 'failed' ? t.couldNot : t.refused),
    more: (s) => (value(s, 'words') ? text.agent.steps.youSaid(field(s, 'words') ?? '') : null),
  },
  search_conversations: {
    mood: 'read',
    icon: 'speech',
    now: (s) => (field(s, 'name') ? t.reading(field(s, 'name') ?? '') : t.searching(field(s, 'words') ?? '')),
    line: (s) => (field(s, 'name') ? (s.state === 'failed' ? t.notRead : t.read)(field(s, 'name') ?? '') : s.state === 'failed' ? t.notSearched : t.searched(field(s, 'words') ?? '')),
    more: (s) => (names(s).length ? t.in(names(s)) : null),
  },
  // how it was called before 1.29.0
  read_thread: {
    mood: 'read',
    icon: 'speech',
    now: (s) => t.reading(field(s, 'name') ?? ''),
    line: (s) => (s.state === 'failed' ? t.notRead : t.read)(field(s, 'name') ?? ''),
  },
}
