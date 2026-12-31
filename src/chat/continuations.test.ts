import { expect, test } from 'vitest'
import type { Message, Step } from '../types'
import { chatTurns } from './continuations'

const ask = (id: string, given = 1): Step => ({
  id, round: 1, tool: 'ask_person', state: 'done', bodyAt: 0, thinkingAt: 0, totalMs: null,
  shown: { questions: [{ question: 'Where?' }], answers: Array.from({ length: given }, () => ({})) },
})
const record = (id: string, parentId: string | null, role: Message['role'], more: Partial<Message> = {}): Message =>
  ({ id, parentId, chatId: 'trip', role, steps: [], without: [], ...more }) as Message
const q = record('q', null, 'user', { skill: { name: 'planning' } })
const a = record('a', 'q', 'assistant', { steps: [ask('first')] })
const marker = record('m', 'a', 'user', { writtenBy: 'answers' })
const b = record('b', 'm', 'assistant', { steps: [ask('second')] })
const next = record('n', 'b', 'user', { writtenBy: 'answers' })
const c = record('c', 'n', 'assistant')
const ids = (line: Message[]) => chatTurns(line).map(x => x.m.id)

test('repeated question continuations retain each real record, marker, and original step ID', () => {
  const turns = chatTurns([q, a, marker, b, next, c])
  expect(turns).toHaveLength(2)
  expect(turns[1]).toEqual({ first: 'a', m: c, end: 5, earlier: [
    { m: a, marker, question: 'first', skill: true }, { m: b, marker: next, question: 'second', skill: false },
  ] })
  expect(turns[1]!.earlier[0]!.m).toBe(a)
  expect(turns[1]!.m).toBe(c)
  expect(ids([q, a, marker])).toEqual(['q', 'a', 'm'])
})
test('real turns, thread messages, quizzes and incomplete cards are never joined', () => {
  for (const writtenBy of [null, 'asked', 'reply', 'results', 'job', 'questions'] as const) {
    expect(ids([a, { ...marker, writtenBy }, b])).toEqual(['a', 'm', 'b'])
  }
  for (const steps of [[], [ask('incomplete', 0)], [{ ...ask('quiz'), tool: 'give_quiz' }], [{ ...ask('waiting'), state: 'asking' as const }]]) {
    expect(ids([{ ...a, steps }, marker, b])).toEqual(['a', 'm', 'b'])
  }
})
test('no crossing a missing parent, another chat, or a stale branch; copies group by the IDs on their own line', () => {
  for (const line of [[a, { ...marker, parentId: null }, b], [a, marker, { ...b, parentId: 'sibling' }], [a, { ...marker, chatId: 'other' }, b]]) {
    expect(chatTurns(line)).toHaveLength(3)
  }
  expect(ids([q, a, marker, b].map(m => ({ ...m, copied: true, chatId: 'branch' })))).toEqual(['q', 'b'])
})
