// What Nano does and says while an answer is written, and once it is there.

import { useJustSaved } from '../memory/Step'
import { whatIs } from '../panel/Card'
import type { Item } from '../panel/items'
import { useFound } from '../panel/state'
import { moodOf } from '../steps/field'
import { kindOf } from '../steps/kinds'
import { isPass, runs } from '../steps/max'
import { useApp } from '../store'
import { text } from '../text'
import type { Message, Progress, Step } from '../types'
import type { Mood } from '../ui/Nano'
import { reads } from './reading'
import type { EarlierPart } from './continuations'

const t = text.chat

export interface Status {
  mood: Mood
  words: string
}

const LONG = 40
const MOODS: Record<Item['kind'], Mood> = { web: 'build', diagram: 'draw', code: 'code', document: 'write' }

/** Something is made in the answer itself: a page, a document, code. */
function making(item: Item): Status {
  const name = item.name && item.name.length > LONG ? `${item.name.slice(0, LONG).trimEnd()}…` : item.name
  if (item.changing) return { mood: MOODS[item.kind], words: t.making.change(name) }
  const drawing = whatIs(item) === text.panel.kinds.drawing
  return { mood: drawing ? 'draw' : MOODS[item.kind], words: drawing ? t.making.diagram(name) : t.making[item.kind](name) }
}

function step(s: Step): Status {
  const kind = kindOf(s)
  return { mood: moodOf(kind, s), words: kind.now(s) }
}

export function useStatus(m: Message, running: Progress | null, asks: boolean, earlier: EarlierPart[]): Status {
  const saved = useJustSaved(m.id)
  const behind = useApp((s) => s.chats.find((c) => c.id === running?.behind)?.title)
  const { items } = useFound()
  const question = useApp((s) => s.open?.messages.find((q) => q.id === m.parentId))
  const project = useApp((s) => s.projects.find((p) => p.id === s.open?.chat.projectId))
  const chats = useApp((s) => s.chats)
  if (asks) return { mood: 'ask', words: text.cards.ask.label }
  if (running) {
    if (m.steps.some((s) => s.state === 'asking')) return { mood: 'ask', words: text.agent.ask.label }
    const now = runs(m)
    const phase = running.phase ?? 'preparing'
    // it writes down what a tool should do, so there is no step of it yet
    const { calling } = running
    if (calling && (!now || isPass(now))) return step({ ...calling, id: '', round: 0, state: 'running', bodyAt: 0, thinkingAt: 0, totalMs: null })
    // after a slow tool it may have to wait for its turn again
    if (now && phase !== 'waiting') return step(now)
    const last = m.steps.at(-1)
    const read = (): Status => ({ mood: 'read', words: reads(m, question, running.from, project?.files.length ?? 0, chats) })
    if (phase === 'reading') {
      // it wrote or thought something already, and then a message came
      if (running.from.length) return read()
      const made = items.find((i) => i.versions.at(-1)?.live || i.changing)
      if (made) return making(made)
      if (m.body.length > (last?.bodyAt ?? 0)) return { mood: 'speak', words: t.answering }
      if (m.thinking.length > (last?.thinkingAt ?? 0)) return { mood: 'think', words: t.thinking }
    }
    if (phase === 'waiting') return { mood: 'wait', words: behind ? t.behind(behind) : t.phases.waiting }
    return phase === 'reading' ? read() : { mood: 'load', words: t.phases[phase] }
  }
  if (saved && m.memory) return { mood: m.memory.act === 'forgot' ? 'remove' : 'save', words: text.memory.now(m.memory) }
  if (m.state === 'failed') return { mood: 'error', words: t.failed }
  if (m.state === 'stopped') return { mood: 'idle', words: t.stopped }
  if (m.state === 'interrupted') return { mood: 'idle', words: t.interrupted }
  if (earlier.length && m.model) {
    // Measured working time only. Waiting for the person is not part of it.
    const ms = [m, ...earlier.map(p => p.m)].map(record => record.totalMs)
    return { mood: 'idle', words: ms.every((n): n is number => n !== null) ? t.worked(ms.reduce((a, b) => a + b, 0)) : t.finished }
  }
  // no model wrote it
  return { mood: 'idle', words: m.model ? t.worked(m.totalMs ?? 0) : text.games.ready }
}
