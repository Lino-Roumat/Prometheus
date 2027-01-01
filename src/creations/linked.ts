import { mobilePlay, nameOf } from '../play/steps'
import { field } from '../steps/field'
import type { Step } from '../types'
import type { Creation } from './state'

interface Chat {
  chatId: string
  linkedProject?: string
  answers: { id: string; createdAt: number; copied: boolean; steps: Step[] }[]
}

export interface Offer {
  chatId: string
  project: string
  messageId: string
  at: number
  step: Step
}

/** Retain only the offers between batches, never the chat bodies or project files. */
export function offers(chats: Chat[]): Offer[] {
  const found: Offer[] = []
  for (const { chatId, linkedProject, answers } of chats) {
    if (!linkedProject) continue
    for (const { id, createdAt, copied, steps } of answers) {
      if (copied) continue
      for (const step of steps) if (mobilePlay(step)) {
        found.push({ chatId, project: linkedProject, messageId: id, at: createdAt, step })
      }
    }
  }
  return found
}

/** The first offer owns the marks. Open the newest successful step for each project page. */
export function linkedCrafts(all: Offer[]) {
  const pages = new Map<string, Omit<Creation, 'pinned' | 'archived'>>()
  for (const { chatId, project, messageId, at, step } of all.sort((a, b) => a.at - b.at)) {
    const path = field(step, 'page')!
    const key = JSON.stringify([project, path])
    const id = pages.get(key)?.item.id ?? messageId + '/play/' + step.id
    pages.set(key, {
      chatId, at, play: step.id,
      item: {
        id, kind: 'web', language: 'html', name: nameOf(step) || path, named: true, changing: false, missed: false,
        versions: [{ ref: step.id, messageId, content: '', live: false, cut: false, at: 0 }],
      },
    })
  }
  return [...pages.values()]
}
