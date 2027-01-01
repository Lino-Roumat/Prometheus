// The pages an answer made or changed, each in one piece, so that Prometheus can play the games among them. See
// core/src/eyes.

import { itemOf, partsOf, whatIs } from '../files/item'
import { call } from '../host'
import { projectOf } from '../projects/state'
import { get } from '../store'
import type { FileInfo, Made, Message, OpenChat } from '../types'
import { findItems } from './items'
import { writtenPage } from './page'

export interface MadePage {
  name: string
  html: string
  file: boolean
  /** The last change to it had no place, because these lines are not in it. */
  lost?: string
}

const read = (f: FileInfo) => call<string>('file_words', { id: f.id })
/** What a page is called that has no name. */
const PAGE = 'the page'

async function inWords({ messages, versions }: OpenChat, { messageId, body, history }: Made): Promise<MadePage[]> {
  if (history !== null) {
    const allowed = new Set([messageId, ...history])
    messages = messages.filter((m) => allowed.has(m.id))
    versions = versions.filter((v) => v.message && allowed.has(v.message))
  }
  const all = messages.map((m): Message => (m.id === messageId ? { ...m, body, state: 'done', problem: null } : m))
  const { items, places } = findItems(all, null, versions)
  const lost = new Map([...places].filter(([ref, p]) => p.item.missed && p.lost !== undefined && ref.startsWith(`${messageId}/`)).map(([, p]) => [p.item, p.lost]))
  const made = items.filter((i) => i.kind === 'web' && i.language !== 'svg' && (i.versions.at(-1)!.messageId === messageId || lost.has(i)))
  return made.map((i) => ({ name: i.name ?? PAGE, html: writtenPage(items, i, i.versions.length - 1), file: false, lost: lost.get(i) }))
}

/** The project's pages that were changed, or that are made of a file that was. */
async function inProject(projectId: string | null, files: string[]): Promise<MadePage[]> {
  if (!projectId || !files.length) return []
  const all = projectOf(get(), projectId)?.files ?? []
  const pages = all.filter((f) => whatIs(f) === 'web')
  const found = await Promise.all(pages.map(async (page) => {
    const content = await read(page)
    const parts = partsOf(page, content, all)
    if (![page, ...parts].some((f) => files.includes(f.id))) return null
    const item = itemOf(page, content)
    const beside = await Promise.all(parts.map(async (f) => itemOf(f, await read(f))))
    return { name: page.name, html: writtenPage(beside, item, 0), file: true }
  }))
  return found.filter((p) => p !== null)
}

export async function madePages(what: Made): Promise<MadePage[]> {
  const chat = await call<OpenChat>('chat', { id: what.chatId })
  return [...await inWords(chat, what), ...await inProject(chat.chat.projectId, what.files)]
}
