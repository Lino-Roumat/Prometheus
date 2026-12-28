import { expect, test } from 'vitest'
import type { Message, WebSource } from '../types'
import { available } from './history'
import { named, withSources } from './sources'

const turn = (id: string, page?: WebSource) => ({
  id, steps: page ? [{ tool: 'web_search', shown: { sources: [page] } }] : [],
}) as Message

test('answers can cite earlier searches but never a future search, even on copy', () => {
  const tide = { n: 1, title: 'Tides', url: 'https://example.org/tides' }
  const messages = [turn('a'), turn('b', tide), turn('c')]
  const body = 'Chair [1]'
  expect(withSources(body, named(body, available(messages, 'a'), []))).toBe(body)
  expect(available(messages, 'b')).toEqual([tide])
  expect(available(messages, 'c')).toEqual([tide])
  expect(available(messages, 'missing')).toEqual([])
  expect(available(messages)).toEqual([tide])
  const changed = { ...tide, title: 'Rain', url: 'https://example.org/rain' }
  const again = [messages[0]!, turn('b', changed), messages[2]!]
  expect(available(again, 'c')).toEqual([changed])
  expect(available(messages, 'c')).toEqual([tide])
})
