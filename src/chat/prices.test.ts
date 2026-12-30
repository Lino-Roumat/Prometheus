import { expect, test } from 'vitest'
import type { Usage } from '../types'
import { chatPrice, credits } from './prices'

test('only verified charges are added, including a reported zero', () => {
  const answer = { place: 'cloud', role: 'assistant', state: 'done', usage: { creditNanos: 100 } as Usage } as const
  expect(credits(0)).toBe('0 credits')
  expect(chatPrice([answer, answer, { ...answer, place: 'local', usage: null }])).toBe(credits(200))
  expect(chatPrice([answer, { ...answer, state: 'stopped' }])).toBe('Price unknown')
  expect(chatPrice([answer, { ...answer, usage: null }])).toBe('Price unknown')
  expect(credits(-1)).toBe('Price unknown')
})
