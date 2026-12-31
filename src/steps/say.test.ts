import { expect, test } from 'vitest'
import { steps } from '../text/steps'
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
  expect(tried('I look.\n\nThe game is ready.', '', 1, 2, 3).answer).toBe('The game is ready.')
  // something was wrong, and it went on
  const t = tried('I look.\n\nThe game is now', '\n\nRepaired.', 1, 2)
  expect([t.answer, t.before.get(1)]).toEqual(['Repaired.', 'The game is now'])
})
test('without steps nothing changes', () => expect(told(m(' a ')).answer).toBe(' a '))
test('thoughts stand in front of the step they led to', () => {
  const thoughts = (thinking: string, ...steps: [round: number, thinkingAt: number][]) =>
    [...thoughtsIn({ thinking, steps: steps.map(([round, thinkingAt]) => ({ round, thinkingAt })) } as unknown as Message)].map(([at, list]) => [at, list.map(t => t.words).join('')])
  expect(thoughts('Look.\n\nAgain.\n\nBlue.', [1, 5], [1, 5], [2, 13])).toEqual([[0, 'Look.'], [2, 'Again.'], [3, 'Blue.']])
  expect(thoughts('Look.', [1, 5], [2, 5])).toEqual([[0, 'Look.']])
  expect(thoughts(' Hm. ')).toEqual([[0, 'Hm.']])
  expect(thoughts('', [1, 0])).toEqual([])
})

test('two thoughts in a single round have their own times, and older answers have none', () => {
  const answer = { ...m(''), thinking: '🌊 One.\n\nTwo.', thinkingMs: 65000 }
  expect(thoughtsIn(answer).get(0)).toEqual([{ from: 0, words: answer.thinking }])
  expect(thoughtsIn({ ...answer, thoughtTimes: [[7, 4000], [13, 61000]] }).get(0)).toEqual([
    { from: 0, words: '🌊 One.', ms: 4000 },
    { from: 7, words: 'Two.', ms: 61000 },
  ])
})

test('only timed thoughts have a duration', () => {
  expect(steps.thought()).toBe('Thoughts')
  expect(steps.thinking(60000)).toBe('Thinking for 1 min')
  expect(steps.thought(61000)).toBe('Thought for 1 min')
})

test('only the whole plain preface to the final question may move when the next answer arrives', () => {
  const lead = (body: string) => told({ body, steps: [{ round: 1, bodyAt: body.length, tool: 'ask_person' }] } as Message)
  expect(lead('First, two questions.').intro).toBe(0)
  for (const content of ['```js widget.js\n1\n```', '[Source](https://one.test)', 'See www.example.com.', 'Email me@example.com.', 'Check the source 【1】.', '<html>🧭</html>', 'Paragraph 1.\n\nParagraph 2.', 'word '.repeat(81)]) {
    const t = lead(content)
    expect(t.intro).toBeUndefined()
    expect(t.answer).toBe(content.trimEnd())
  }
})

test('a short unconfirmed delivery claim remains in the guarded answer body', () => {
  for (const [body, attempted] of [['I opened the pull request.', false], ['Sent!', true]] as const) {
    const earlier = attempted ? [{ tool: 'open_pull_request', round: 1, bodyAt: 0, state: 'failed' }] : []
    const t = told({ body, steps: [...earlier, { tool: 'ask_person', round: 2, bodyAt: body.length }] } as Message)
    expect(t.intro).toBeUndefined()
    expect(t.answer).toBe(body)
  }
})
