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

/** How sharing out work and what chats of a project say to each other look, by the name of the tool. */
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
    reads: (s) => field(s, 'name') && t.reading(field(s, 'name')!),
    line: (s) => (field(s, 'name') ? (s.state === 'failed' ? t.notRead : t.read)(field(s, 'name') ?? '') : s.state === 'failed' ? t.notSearched : t.searched(field(s, 'words') ?? '')),
    more: (s) => (names(s).length ? t.in(names(s)) : null),
  },
  ask_coordinator: {
    mood: 'threads',
    icon: 'speech',
    now: () => t.asking,
    line: (s) => (s.state === 'done' ? t.asked : t.notAsked),
    more: (s) => field(s, 'question'),
  },
  tell_conversations: {
    mood: 'threads',
    icon: 'speech',
    now: () => t.telling,
    line: (s) => (s.state === 'done' ? t.told(names(s), Number(value(s, 'count') ?? 0)) : t.notTold),
    more: (s) => field(s, 'message'),
  },
  // how it was called before 1.29.0
  read_thread: {
    mood: 'read',
    icon: 'speech',
    now: (s) => t.reading(field(s, 'name') ?? ''),
    line: (s) => (s.state === 'failed' ? t.notRead : t.read)(field(s, 'name') ?? ''),
  },
}
