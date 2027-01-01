import { expect, test, vi } from 'vitest'
import type { Message, OpenChat } from '../types'
import { call } from '../host'
import { madePages } from './made'

vi.mock('../host', () => ({ call: vi.fn() }))
vi.mock('../store', () => ({ get: vi.fn() }))
vi.mock('../projects/state', () => ({ projectOf: vi.fn() }))

test('verification only inlines scripts from permitted messages and versions', async () => {
  const script = (id: string) => ({ id, role: 'assistant', steps: [], body: '```js ' + id + '.js\nconst x = 1;\nalert("' + id + '823")\n```' }) as unknown as Message
  const chat = {
    chat: { projectId: null },
    messages: [script('private'), script('public'), script('now')],
    versions: [{ file: 'old', creation: 'old/0', name: 'held.js', kind: 'code', language: 'js', content: 'const x = 1;\nalert("held823")', message: 'private' }],
  } as unknown as OpenChat
  vi.mocked(call).mockResolvedValue(chat)
  const body = '```html index.html\n<!doctype html>\n<script src="private.js"></script>\n<script src="held.js"></script>\n<script src="public.js"></script>\n```'
  const event = { ask: 'verify', chatId: 'test', messageId: 'now', body, files: [] }
  const online = (await madePages({ ...event, history: ['public'] }))[0]!.html
  const local = (await madePages({ ...event, history: null }))[0]!.html
  expect(online).toContain('public823')
  for (const marker of ['private823', 'held823']) {
    expect(local).toContain(marker)
    expect(online).not.toContain(marker)
  }
})
