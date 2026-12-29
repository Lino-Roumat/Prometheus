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
