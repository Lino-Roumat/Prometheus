import { expect, test } from 'vitest'
import { Inventory, Parsed } from './inventory'

const wait = () => new Promise(resolve => setTimeout(resolve, 0))
const deferred = <T>() => {
  let finish!: (value: T) => void
  const result = new Promise<T>(resolve => { finish = resolve })
  return { result, finish }
}

test('same project and exact revision share one scan, different scopes never do', async () => {
  const inventory = new Inventory<{ revision: string; rows: string[] }>()
  const first = deferred<{ revision: string; rows: string[] }>()
  let scans = 0
  let r = 'initial'
  const one = (scope: string) => inventory.get(scope, () => true, async () => r, async () => {
    scans++
    return scope === 'a' ? first.result : { revision: r, rows: [scope] }
  })
  const a = one('a'), b = one('a'), c = one('b')
  await wait()
  expect(scans).toBe(2)
  first.finish({ revision: r, rows: ['a'] })
  expect((await a)?.rows).toEqual(['a'])
  expect((await b)?.rows).toEqual(['a'])
  expect((await c)?.rows).toEqual(['b'])
  expect(await one('a')).toBe(await a)
  expect(scans).toBe(2)
  r = 'changed'
  const fresh = await inventory.get('a', () => true, async () => r, async () => ({ revision: r, rows: [] }))
  expect(fresh?.rows).toEqual([])
})

test('a revision change during the last page discards the obsolete inventory', async () => {
  const inventory = new Inventory<{ revision: string; rows: string[] }>()
  let r = 'initial', scans = 0
  const result = await inventory.get('project', () => true, async () => r, async () => {
    scans++
    if (scans === 1) {
      r = 'deleted'
      return { revision: 'initial', rows: ['old craft'] }
    }
    return { revision: r, rows: [] }
  })
  expect(scans).toBe(2)
  expect(result).toEqual({ revision: 'deleted', rows: [] })
})

test('cancelling one requester does not abandon a matching requester', async () => {
  const inventory = new Inventory<{ revision: string }>()
  const found = deferred<{ revision: string }>()
  let first = true, scans = 0
  const read = async (current: () => boolean) => {
    scans++
    const value = await found.result
    return current() ? value : undefined
  }
  const a = inventory.get('a', () => first, async () => 'r', read)
  const b = inventory.get('a', () => true, async () => 'r', read)
  await wait()
  first = false
  found.finish({ revision: 'r' })
  expect(await a).toBeUndefined()
  expect(await b).toEqual({ revision: 'r' })
  expect(scans).toBe(1)
})

test('chat parsing reuses exact inputs only, and evicts old input to stay bounded', () => {
  const parsed = new Parsed<object>(16)
  const make = () => ({})
  const one = parsed.get('a', 'body', make)
  expect(parsed.get('a', 'body', make)).toBe(one)
  const different = parsed.get('a', 'new body', make)
  expect(different).not.toBe(one)
  parsed.get('b', 'another', make)
  expect(parsed.get('a', 'new body', make)).not.toBe(different)
})


test('oversize inventories are not retained after their subscribers finish', async () => {
  const inventory = new Inventory<{ revision: string; text: string }>(2, value => value.text.length, 4)
  let scans = 0
  const get = () => inventory.get('a', () => true, async () => 'r', async () => {
    scans++
    return { revision: 'r', text: 'oversize' }
  })
  expect(await get()).toEqual(await get())
  expect(scans).toBe(2)
})
