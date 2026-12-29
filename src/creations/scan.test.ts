import { expect, test } from 'vitest'
import { scan } from './scan'

test('moving the last chat to the front and deleting a loaded chat each restart the list', async () => {
  const ids = Array.from({ length: 1000 }, (_, i) => i)
  const offsets: number[] = []
  const read = async (from: number) => {
    offsets.push(from)
    if (offsets.length === 2) ids.unshift(ids.pop()!)
    if (offsets.length === 5) ids.splice(1, 1)
    const revision = offsets.length < 2 ? 'initial' : offsets.length < 5 ? 'edited' : 'deleted'
    return { revision, ids: ids.slice(from, from + 256), next: from + 256 < ids.length ? from + 256 : null }
  }
  const result = await scan(read, (page) => ({ marks: page.revision, rows: [] as number[] }),
    (list, page) => list.rows.push(...page.ids), () => true)
  expect(offsets).toEqual([0, 256, 0, 256, 512, 0, 256, 512, 768])
  expect(result).toEqual({ marks: 'deleted', rows: ids })
  expect(new Set(result?.rows).size).toBe(999)
})

test('leaving during the last request discards the partial list and stops processing', async () => {
  let here = true
  const processed: number[] = []
  const result = await scan(async (from) => {
    if (from === 1) here = false
    return { revision: 'same', from, next: from === 0 ? 1 : null }
  }, () => [], (_, page) => processed.push(page.from), () => here)
  expect(processed).toEqual([0])
  expect(result).toBeUndefined()
})
