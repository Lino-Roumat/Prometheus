import { expect, test } from 'vitest'
import { indexCreations, initial, matchCreations, ranked, scopeFor } from './workspace'

test('local dates include the final day and go back six midnights for a week', () => {
  const now = new Date(2026, 2, 30, 12)
  const week = scopeFor({ ...initial, date: 'week' }, now)
  expect(week.after).toBe(new Date(2026, 2, 24).getTime())
  expect(week.before).toBe(new Date(2026, 2, 31).getTime())
  expect(scopeFor({ ...initial, date: 'range', from: '2026-03-24', to: '2026-03-30' })).toEqual(week)
  expect(scopeFor({ ...initial, date: 'any', from: '2026-01-01' }).after).toBeNull()
})

test('creations match whole words, the final prefix, project and version date', () => {
  const project = new Map([['c', 'p']])
  const index = indexCreations([{ chatId: 'c', id: 'm/0', title: 'Café', content: 'On the waterfront', updatedAt: 50, archived: false, ref: 'a' }])
  const scope = scopeFor({ ...initial, project: 'p' })
  const hits = matchCreations(index, 'cafe water', scope, project)
  expect(hits[0]).toMatchObject({ title: 'Café', ref: 'a', projectId: 'p', excerpt: 'On the waterfront' })
  expect(hits[0]).not.toHaveProperty('content')
  for (const q of ['***', 'front', 'caf water', 'cafe river']) expect(matchCreations(index, q, scope, project)).toEqual([])
  expect(matchCreations(index, 'cafe', { ...scope, before: 50 }, project)).toEqual([])
  expect(matchCreations(index, 'cafe', { ...scope, projectId: 'other' }, project)).toEqual([])
  expect(matchCreations(index, 'cafe', scope, new Map())).toEqual([])
  const other = { ...hits[0]!, title: 'Not a title match' }
  expect(ranked([other, ...hits], 'cafe')[0]).toBe(hits[0])
})
