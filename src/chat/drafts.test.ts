import { beforeEach, expect, test } from 'vitest'
import type { FileInfo } from '../types'
import { accepted, changeDraft, drafts, unsentWords } from './drafts'

beforeEach(() => drafts.clear())

test('the first send moves only unsent words and attachments into the opened chat', () => {
  const file = (id: string) => ({ id }) as FileInfo
  changeDraft('new', () => ({ words: 'first', files: [file('sent')] }))
  const sent = drafts.get('new')!
  changeDraft('new', d => ({ words: 'second', files: [...d.files, file('later')] }))
  accepted('new', sent, 'opened')
  expect(unsentWords()).toEqual({ opened: 'second' })
  expect(drafts.get('opened')?.files.map(f => f.id)).toEqual(['later'])
})

test('retyping exactly the same message is a new revision', () => {
  changeDraft('chat', () => ({ words: 'more', files: [] }))
  const sent = drafts.get('chat')!
  changeDraft('chat', () => ({ words: '', files: [] }))
  changeDraft('chat', () => ({ words: 'more', files: [] }))
  accepted('chat', sent, 'chat')
  expect(unsentWords()).toEqual({ chat: 'more' })
})

test('adding a file alone does not keep the words that were sent', () => {
  changeDraft('chat', () => ({ words: 'sent', files: [] }))
  const sent = drafts.get('chat')!
  changeDraft('chat', d => ({ ...d, files: [{ id: 'later' } as FileInfo] }))
  accepted('chat', sent, 'chat')
  expect(drafts.get('chat')?.words).toBe('')
  expect(drafts.get('chat')?.files).toHaveLength(1)
})
