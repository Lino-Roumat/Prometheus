import { afterEach, beforeEach, expect, test, vi } from 'vitest'
import type { FileInfo } from '../types'
import { Checkpoints } from './checkpoints'
import { accepted, changeDraft, drafts, putBack, setCheckpoints, whileSending } from './drafts'

beforeEach(() => { vi.useFakeTimers() })
afterEach(() => {
  setCheckpoints(undefined)
  drafts.clear()
  vi.useRealTimers()
})

test('steady typing saves the latest words and file IDs only, without paths, names or skill data', async () => {
  const save = vi.fn(async (_batch: object) => {})
  setCheckpoints(new Checkpoints(save, () => {}))
  changeDraft('new', () => ({ words: 'a', files: [{ id: 'local-id', name: 'secret' } as FileInfo], skill: 'secret' }))
  await vi.advanceTimersByTimeAsync(200)
  changeDraft('new', d => ({ ...d, words: 'ab' }))
  changeDraft('new:p', d => ({ ...d, words: 'line 1\nline 2' }))
  expect(save).not.toHaveBeenCalled()
  await vi.advanceTimersByTimeAsync(100)
  expect(save.mock.calls).toEqual([[{ new: { words: 'ab', ids: ['local-id'] }, 'new:p': { words: 'line 1\nline 2' } }]])
  drafts.clear()
  putBack({ new: 'ab' })
  expect(drafts.get('new')).toEqual({ words: 'ab', files: [] })
})

test('a failed save warns, retries, and never replaces an edit already queued behind it', async () => {
  const warn = vi.fn()
  const save = vi.fn(async (_batch: object) => {})
  let fail!: () => void
  save.mockImplementationOnce(() => new Promise<void>((_, reject) => { fail = reject }))
  const writer = new Checkpoints(save, warn)
  writer.change('new', { words: 'old' })
  writer.change('other', { words: 'retry me' })
  const slow = writer.flush()
  await Promise.resolve()
  writer.change('new', { words: '' })
  const clearing = writer.flush()
  fail()
  await Promise.all([slow, clearing])
  expect(warn).toHaveBeenCalledTimes(1)
  await vi.advanceTimersByTimeAsync(3000)
  expect(save.mock.calls.slice(1)).toEqual([[{ new: { words: '' } }], [{ other: { words: 'retry me' } }]])
})

test('a failed send retains the whole input, and accepting the retry transfers just the new text', async () => {
  const save = vi.fn(async (_batch: object) => {})
  const writer = new Checkpoints(save, () => {})
  setCheckpoints(writer)
  changeDraft('new', d => ({ ...d, words: 'first' }))
  await expect(whileSending('new', drafts.get('new')!, async () => {
    changeDraft('new', d => ({ ...d, words: 'first message' }))
    throw new Error('offline')
  })).rejects.toThrow('offline')
  expect(save).toHaveBeenLastCalledWith({ new: { words: 'first message' } })
  const sent = drafts.get('new')!
  await whileSending('new', sent, async () => {
    changeDraft('new', d => ({ ...d, words: 'first message and more' }))
    accepted('new', sent, 'opened')
  })
  expect(save).toHaveBeenLastCalledWith({ new: { words: '' }, opened: { words: 'and more' } })
})
