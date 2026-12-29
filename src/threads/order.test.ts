import { expect, test } from 'vitest'
import type { Chat } from '../types'
import { standOf, treeOf } from './order'

const chat = (id: string, more: Partial<Chat> = {}): Chat => ({
  id, title: id, named: false, pinned: false, model: null, effort: 'off', createdAt: 0, updatedAt: 0, projectId: 'p', web: false, branchOf: null, parent: null, worksFor: null, waits: false, asks: false, archived: false, last: 'done', ...more,
})
const quiet = { asking: [], busy: [], waiting: [], chats: [] }
const given = { parent: 'main' }

test('a thread says what it needs, and one of your own only while it works', () => {
  const now = { asking: [{ step: 's', chat: 'a' }], busy: ['a', 'b', 'c'], waiting: ['c'], chats: [] }
  expect(['a', 'b', 'c'].map((id) => standOf(now, chat(id, given)))).toEqual(['asks', 'working', 'waiting'])
  expect(standOf(quiet, chat('d', { ...given, last: 'interrupted' }))).toBe('stopped')
  expect(standOf(quiet, chat('d', { last: 'failed' }))).toBe(null)
  // it asked the chat above, which decides, or was stopped before it did
  expect(standOf({ ...quiet, busy: ['main'] }, chat('d', { ...given, asks: true }))).toBe('wonders')
  expect(standOf(quiet, chat('d', { ...given, asks: true }))).toBe('stopped')
})

test('a conversation that was asked by another one stays on its own, and says how far it is until that is done', () => {
  const asked = chat('hero', { worksFor: 'map', updatedAt: 9 })
  const chats = [chat('map', { waits: true }), asked]
  expect(treeOf('p', { ...quiet, chats }).map((t) => [t.chat.id, t.depth, t.stand])).toEqual([['hero', 0, 'done'], ['map', 0, null]])
  expect(standOf({ ...quiet, busy: ['map'], chats }, { ...asked, asks: true })).toBe('wonders')
  expect(standOf(quiet, { ...asked, worksFor: null })).toBe(null)
  // a thread can be asked something by the one it started, and the way through all of them ends
  const thread = chat('scene', { parent: 'hero', waits: true })
  const round = [thread, chat('hero', { worksFor: 'scene' })]
  expect(standOf({ ...quiet, chats: round, busy: ['hero'] }, thread)).toBe('working')
})

test('threads that were started together stay in their order', () => {
  const chats = [
    chat('three', { ...given, createdAt: 9002, updatedAt: 9100 }),
    chat('one', { ...given, createdAt: 9000, updatedAt: 9300 }),
    chat('mine', { createdAt: 100, updatedAt: 9200 }),
    chat('two', { ...given, createdAt: 9001, updatedAt: 9900 }),
    chat('before', { ...given, createdAt: 10, updatedAt: 40 }),
  ]
  expect(treeOf('p', { ...quiet, chats }).map((t) => t.chat.id)).toEqual(['one', 'two', 'three', 'mine', 'before'])
})

test('what needs you comes first, work keeps its order, and branches follow their chat', () => {
  const chats = [
    chat('main'),
    chat('elsewhere', { projectId: 'q' }),
    chat('old', { updatedAt: 1 }),
    chat('new', { updatedAt: 9 }),
    chat('act two', { ...given, createdAt: 2 }),
    chat('act one', { ...given, createdAt: 1 }),
    chat('asks', { ...given, createdAt: 3 }),
    chat('off', { branchOf: 'old', updatedAt: 2 }),
    chat('off again', { branchOf: 'off', createdAt: 5, updatedAt: 3 }),
    chat('from main', { branchOf: 'main', updatedAt: 0 }),
  ]
  const now = { asking: [{ step: 's', chat: 'asks' }], busy: ['act one', 'act two', 'asks'], waiting: ['act two'], chats }
  expect(treeOf('p', now).map((t) => `${t.depth} ${t.chat.id}`)).toEqual(['0 main', '1 asks', '1 act one', '1 act two', '1 from main', '0 new', '0 old', '1 off', '2 off again'])
})

test('a thread that shared out its job is as far as its own threads are', () => {
  const act = chat('act', { ...given, waits: true })
  const chats = [chat('main'), chat('other', given), act, chat('scene', { parent: 'act' }), chat('line', { parent: 'scene' })]
  expect(standOf({ ...quiet, chats }, act)).toBe('stopped')
  expect(standOf({ ...quiet, chats, busy: ['scene'] }, act)).toBe('working')
  const asks = { ...quiet, chats, busy: ['line'], asking: [{ step: 's', chat: 'line' }] }
  expect(standOf(asks, act)).toBe('asks')
  expect(standOf(asks, { ...act, waits: false })).toBe('done')
  expect(treeOf('p', asks).map((t) => t.chat.id)).toEqual(['main', 'act', 'scene', 'line', 'other'])
})
