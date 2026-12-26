import { expect, test } from 'vitest'
import type { Message } from '../types'
import { thoughtsIn, told } from './say'

const m = (body: string, ...steps: [round: number, bodyAt: number][]) =>
  ({ body, steps: steps.map(([round, bodyAt]) => ({ round, bodyAt })) }) as unknown as Message

test('short words between steps are not part of the answer', () => {
  const t = told(m('I look.\n\nAnd again.\n\nIt is blue.', [1, 7], [1, 7], [2, 19]))
  expect([...t.before]).toEqual([[0, 'I look.'], [2, 'And again.']])
  expect(t.answer).toBe('It is blue.')
})
test('long words and code always stay in the answer', () => {
  const code = 'Here:\n```js a.js\n1\n```'
  expect(told(m(`${code}\n\nDone.`, [1, code.length])).answer).toBe(`${code}\n\nDone.`)
  const long = 'word '.repeat(80).trim()
  expect(told(m(`${long}\n\nDone.`, [1, long.length])).answer).toBe(`${long}\n\nDone.`)
})
test('words that lead to a question for the person stay, unless the answer goes on after it', () => {
  const asked = (body: string, ...steps: [round: number, bodyAt: number, tool: string][]) =>
    told({ body, steps: steps.map(([round, bodyAt, tool]) => ({ round, bodyAt, tool })) } as unknown as Message)
  const t = asked('I look.\n\nWhere to?\n', [1, 7, 'web_search'], [2, 19, 'start_threads'], [2, 19, 'ask_person'])
  expect([...t.before]).toEqual([[0, 'I look.']])
  expect(t.answer).toBe('Where to?')
  expect(asked('Where to?\n\nLisbon it is.', [1, 9, 'ask_person']).answer).toBe('Lisbon it is.')
})
test('the last words stay the answer when Prometheus tries out what was made after them', () => {
  const tried = (first: string, then: string, ...rounds: number[]) =>
    told({ body: first + then, steps: rounds.map((round, n) => ({ round, bodyAt: n ? first.length : 7, tool: n ? 'try_page' : 'write_file', shown: n ? { itself: true } : null })) } as unknown as Message)
  expect(tried('I look.\n\nThe game is ready.', '', 1, 2, 2).answer).toBe('The game is ready.')
  // something was wrong, and it went on
  const t = tried('I look.\n\nThe game is now', '\n\nRepaired.', 1, 2)
  expect([t.answer, t.before.get(1)]).toEqual(['Repaired.', 'The game is now'])
})
test('without steps nothing changes', () => expect(told(m(' a ')).answer).toBe(' a '))
test('thoughts stand in front of the step they led to', () => {
  const thoughts = (thinking: string, ...steps: [round: number, thinkingAt: number][]) =>
    [...thoughtsIn({ thinking, steps: steps.map(([round, thinkingAt]) => ({ round, thinkingAt })) } as unknown as Message)]
  expect(thoughts('Look.\n\nAgain.\n\nBlue.', [1, 5], [1, 5], [2, 13])).toEqual([[0, 'Look.'], [2, 'Again.'], [3, 'Blue.']])
  expect(thoughts('Look.', [1, 5], [2, 5])).toEqual([[0, 'Look.']])
  expect(thoughts(' Hm. ')).toEqual([[0, 'Hm.']])
  expect(thoughts('', [1, 0])).toEqual([])
})
