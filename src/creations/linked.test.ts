import { expect, test } from 'vitest'
import type { Step } from '../types'
import { linkedCrafts, offers } from './linked'

function offer(project: string, page: string, at: number, name: string) {
  const step = { id: 'step' + at, tool: 'show_app', state: 'done', shown: { name, page } } as Step
  return { linkedProject: project, chatId: 'chat' + at, answers: [{ id: 'answer' + at, createdAt: at, copied: false, steps: [step] }] }
}

test('repeat offers preserve the original marks and open the newest step across chats', () => {
  const first = offer('a', 'game/index.html', 1, 'Boat')
  const later = offer('a', 'game/index.html', 2, 'Sail')
  const all = linkedCrafts(offers([later, first, offer('b', 'game/index.html', 3, 'Sail'), offer('a', 'index.html', 4, 'Sail')]))
  expect(all).toHaveLength(3)
  expect(all[0]).toMatchObject({ chatId: 'chat2', play: 'step2', item: { id: 'answer1/play/step1', name: 'Sail', versions: [{ content: '' }] } })
})

test('copied, disconnected and command-based offers stay out of Crafts', () => {
  const c = offer('a', 'index.html', 1, 'Sail')
  expect(offers([{ ...c, linkedProject: undefined }])).toEqual([])
  c.answers[0]!.copied = true
  expect(offers([c])).toEqual([])
  c.answers[0]!.copied = false
  c.answers[0]!.steps[0]!.shown = { page: 'index.html', command: 'node server.js' }
  expect(offers([c])).toEqual([])
})
