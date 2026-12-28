import { afterEach, expect, test } from 'vitest'
import { Checkpoints } from './checkpoints'
import { accepted, changeDraft, drafts, forgetRemoved, unsentWords, setCheckpoints, whileSending } from './drafts'

afterEach(() => {
  setCheckpoints(undefined)
  drafts.clear()
})

const type = (id: string, words: string) => changeDraft(id, d => ({ ...d, words }))

test('erasing a follow-up before the first reply clears both possible saved locations', async () => {
  const writes: object[] = []
  const writer = new Checkpoints(async batch => writes.push(batch), () => {})
  setCheckpoints(writer)
  type('new', 'hello')
  const sent = drafts.get('new')!
  await whileSending('new', sent, async () => {
    type('new', 'hello world')
    await writer.flush()
    expect(writes.at(-1)).toMatchObject({ new: { after: 'world' } })
    type('new', '')
    accepted('new', sent, 'opened')
  })
  expect(writes.at(-1)).toEqual({ new: { words: '' }, opened: { words: '' } })
})

test('remote deletion still clears drafts when another chat or project replaces it', () => {
  for (const id of ['old', 'project', 'new:project', 'new', 'keep']) type(id, id)
  forgetRemoved([{ id: 'old' }, { id: 'keep' }], [{ id: 'replacement' }, { id: 'keep' }])
  forgetRemoved([{ id: 'project' }], [{ id: 'other' }], true)
  expect(unsentWords()).toEqual({ new: 'new', keep: 'keep' })
})
