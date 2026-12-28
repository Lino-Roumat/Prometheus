import { expect, test } from 'vitest'
import { newest } from './newest'

test('shared creations keep the newest copy, first on ties, in display order', () => {
  const a = { item: { id: 'a' }, at: 2 }
  const b = { item: { id: 'b' }, at: 2 }
  const newer = { ...a, at: 3 }
  const kept = newest([a, b, newer, { ...newer }, b, a])
  expect(kept).toEqual([b, newer])
  expect(kept[1]).toBe(newer)
  expect(newest([])).toEqual([])
})
