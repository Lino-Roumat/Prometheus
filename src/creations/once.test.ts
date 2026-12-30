import { expect, test } from 'vitest'
import { once } from './once'

test('what was saved into a project as it is in the chat is listed once', () => {
  const made = (chatId: string, contents: string[], inFiles?: string) => ({ chatId, inFiles, item: { versions: contents.map((content) => ({ content })) } })
  const page = made('a', ['one', 'two\nlines'])
  const same = made('a', ['two\r\nlines\r\n'], 'p')
  const changed = made('a', ['three'], 'p')
  const elsewhere = made('b', ['one'], 'p')
  const alone = made('', ['one'], 'p')
  expect(once([same, page, changed, elsewhere, alone])).toEqual([page, changed, elsewhere, alone])
})

test('a removed or archived original never hides the visible saved copy', () => {
  const page = { chatId: 'c', item: { id: 'm/0', versions: [{ content: 'hello' }] } }
  const file = { chatId: 'c', item: { id: 'file/x', versions: [{ content: '' }] }, inFiles: 'p', duplicates: ['m/0'] }
  expect(once([file])).toEqual([file])
  expect(once([page, file])).toEqual([page])
  const archived = { ...page, archived: true }
  expect(once([archived, file])).toEqual([archived, file])
  expect(once([page, { ...file, duplicates: [] }])).toHaveLength(2)
})
