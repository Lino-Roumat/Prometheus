import { expect, test } from 'vitest'
import type { Usage } from '../types'
import { text } from '../text'
import { contextUsed, latestMeasuredAnswer } from './contextUsage'

const measurement: Usage = { input: 12_300, output: 100, context: 12_400, limit: 32_768, speed: null, inputGuessed: false, outputGuessed: false }
const one = { role: 'assistant' as const, model: 'one', usage: measurement }
const first = { chat: { id: 'a' }, messages: [one] }

test('shows saved counts, including estimated counts and a genuine zero', () => {
  const ordinary = contextUsed(measurement)!
  expect(text.usage.contextSummary(ordinary.used, ordinary.limit, Math.round(100 * ordinary.share))).toBe('Context used: 12,400 of 32,768 (38%)')
  expect(ordinary.full).toBe(false)
  expect(contextUsed({ ...measurement, inputGuessed: true })?.used).toBe('≈12,400')
  expect(contextUsed({ ...measurement, outputGuessed: true })?.used).toBe('≈12,400')
  expect(contextUsed({ ...measurement, context: 0 })?.share).toBe(0)
})

test('warns above 80%, not at 80% or on rounded percentages alone', () => {
  const n = (context: number) => contextUsed({ ...measurement, context, limit: 1000 })
  expect(n(799)?.full).toBe(false)
  expect(n(800)?.full).toBe(false)
  expect(n(801)?.full).toBe(true)
})

test('no number is invented for new chats, absent usage, or invalid limits', () => {
  expect(latestMeasuredAnswer(null, undefined, 'one')).toBeNull()
  expect(latestMeasuredAnswer(first, undefined, 'one')).toBeNull()
  expect(contextUsed(null)).toBeNull()
  for (const limit of [null, 0, -1, NaN]) expect(contextUsed({ ...measurement, limit })).toBeNull()
  expect(contextUsed({ ...measurement, context: NaN })).toBeNull()
})

test('uses the last measured answer, and does not search older answers for a matching model', () => {
  const two = { ...one, model: 'two', usage: { ...measurement, context: 999 } }
  const open = { ...first, messages: [one, two, { ...two, role: 'user' as const }, { ...two, usage: null }] }
  expect(latestMeasuredAnswer(open, 'a', 'two')).toBe(two)
  expect(latestMeasuredAnswer(open, 'a', 'one')).toBeNull()
  expect(latestMeasuredAnswer(open, 'a', undefined)).toBeNull()
})

test('switching chats never borrows a measurement from the previous chat', () => {
  const second = { chat: { id: 'b' }, messages: [{ ...one, usage: { ...measurement, context: 234 } }] }
  expect(latestMeasuredAnswer(first, 'a', 'one')?.usage.context).toBe(12400)
  expect(latestMeasuredAnswer(first, 'b', 'one')).toBeNull()
  expect(latestMeasuredAnswer(second, 'b', 'one')?.usage.context).toBe(234)
})
