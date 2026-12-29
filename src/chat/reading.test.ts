import { expect, test, vi } from 'vitest'
import type { Chat, Message, Step } from '../types'
import { reads } from './reading'

// the pictures under a step ask the core for them
vi.mock('../host', () => ({ call: vi.fn(), asProblem: (e: unknown) => e }))

const chats = [{ id: 'main', main: true, title: 'Boat' }, { id: 'a', main: false, title: 'Sails' }, { id: 'b', main: false, title: 'Oars' }, { id: 'c', main: false, title: 'Ropes' }] as Chat[]
const file = (name: string, link?: object) => ({ id: name, name, link })
const question = (q: object = {}) => ({ body: 'hi', parentId: 'before', writtenBy: null, brings: [], files: [], skill: null, ...q }) as unknown as Message
const answer = (...steps: object[]) => ({ body: '', steps }) as unknown as Message
const step = (tool: string, shown: object = {}, state: Step['state'] = 'done', round = 1) => ({ id: tool, tool, shown, state, round })
const first = (q: object = {}, from: string[] = [], files = 0) => reads(answer(), question(q), from, files, chats)
const then = (...steps: object[]) => reads(answer(...steps), question(), [], 0, chats)

test('a question is read with all that goes along', () => {
  expect(first()).toBe('Reading your message')
  expect(first({ files: [file('plan.pdf')] })).toBe('Reading your message and plan.pdf')
  expect(first({ body: '', files: [file('plan.pdf'), file('b.txt')] })).toBe('Reading 2 files')
  expect(first({ files: [file('Sails', { chat: 'a' })] })).toBe('Reading your message and “Sails”')
  expect(first({ skill: { name: 'tidy' } }, ['a', 'a', 'main', 'gone'])).toBe('Reading your message, the skill “tidy”, “Sails” and the main chat')
  expect(first({}, ['a', 'b', 'c'])).toBe('Reading your message and 3 other conversations')
  expect(first({ files: [file(`${'long '.repeat(20)}.txt`)] }).length).toBeLessThan(80)
})
test('the files of a project are new only with the first question', () => {
  expect(first({ parentId: null }, [], 4)).toBe('Reading your message and 4 project files')
  expect(first({}, [], 4)).toBe('Reading your message')
})
test('what conversations send each other has words of its own', () => {
  const brings = (...ids: string[]) => ids.map((thread) => ({ thread, name: 'Old name', answer: 'x' }))
  expect(first({ writtenBy: 'job' })).toBe('Reading its job')
  expect(first({ writtenBy: 'results', body: '', brings: brings('a') })).toBe('Reading what came back from “Sails”')
  expect(first({ writtenBy: 'results', body: '', brings: brings('a', 'b', 'c') })).toBe('Reading what came back from 3 conversations')
  expect(first({ writtenBy: 'questions', brings: brings('gone') })).toBe('Reading a question from “Old name”')
  expect(first({ writtenBy: 'reply', brings: brings('main') })).toBe('Reading the answer from the main chat')
  expect(first({ writtenBy: 'reply', body: '', brings: [] })).toBe('Reading its job')
  expect(first({ writtenBy: 'answers', body: '' })).toBe('Reading your answers')
  expect(reads(answer(step('run')), question(), ['main'], 0, chats)).toBe('Reading a message from the main chat')
})
test('after a step it reads what that brought', () => {
  expect(then(step('read_file', { path: 'src/sail.js' }))).toBe('Reading sail.js')
  expect(then(step('read_file', { path: 'a.js' }), step('read_project_file', { name: 'b.md' }))).toBe('Reading 2 files')
  expect(then(step('run', {}, 'done', 1), step('read_page', { what: 'https://www.boats.org/x' }, 'done', 2))).toMatch(/^Reading .*boats\.org$/)
  expect(then(step('search_conversations', { name: 'Sails' }))).toBe('Reading “Sails”')
  expect(then(step('search_conversations', { words: 'sail' }))).toBe('Reading what it found')
  expect(then(step('find_text'), step('read_file', { path: 'a.js' }))).toBe('Reading what it found')
  expect(then(step('run'))).toBe('Reading the result')
  expect(then(step('run', {}, 'failed'))).toBe('Reading what went wrong')
  expect(then(step('run', {}, 'refused'))).toBe('Reading your answer')
  expect(then(step('to_do'))).toBe('Reading its list of steps')
  expect(then(step('to_do'), step('read_file', { path: 'a.js' }))).toBe('Reading a.js')
})
