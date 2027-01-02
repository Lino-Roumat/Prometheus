// Everything models made in any chat. The core hands over the answers, and the same search as in a chat finds
// what is in them, so there is only one idea of what a creation is.

import { useEffect, useState } from 'react'
import { call } from '../host'
import { findItems, isBuilt, isPart, type Item, type Version } from '../panel/items'
import { titleOf, whatIs } from '../panel/Card'
import { scan } from './scan'
import { Inventory, Parsed } from './inventory'
import { linkedCrafts, offers, type Offer } from './linked'
import { newest } from './newest'
import { matching, once } from './once'
import { makers } from '../ears'
import { FILE, itemOf } from '../files/item'
import { openCreation } from '../panel/state'
import { attempt, openProject, useApp } from '../store'
import type { Held, Wanted } from '../links/types'
import type { Message } from '../types'

export interface Creation {
  play?: string
  item: Item
  /** Empty for a file of a project whose chat is gone. */
  chatId: string
  /** The project, when it is one of its files. Then it is a craft and a project file at once. */
  inFiles?: string
  /** When its last version was written. */
  at: number
  pinned: boolean
  archived: boolean
  duplicates?: string[]
}
type Made = Omit<Creation, 'pinned' | 'archived'>
/** `hidden` is in the archive, `deleted` out of every list. */
interface Mark { id: string; pinned: boolean; hidden: boolean; deleted?: boolean }
type Change = Partial<Omit<Mark, 'id'>>
interface Makers {
  revision: string
  /** `copied` is only there because a change needs it. It is listed in the chat it was copied from. */
  chats: { chatId: string; linkedProject?: string; answers: (Pick<Message, 'id' | 'body' | 'createdAt' | 'steps'> & { copied: boolean; ended: boolean })[]; versions: Held[] }[]
  marked: Mark[]
  files: { id: string; name: string; at: number; projectId: string; chatId: string | null }[]
  next: number | null
}

/** Code without a name of its own is only an example now and then. Everything else that a model makes is listed. */
const isShown = (item: Item) => !isPart(item) && (item.kind !== 'code' || (item.named && !!item.name))

// Include retained versions when bounding both caches in text code units.
const sizeOf = (made: Made[]) => made.reduce((size, { item }) => size + 256 + item.versions.reduce((n, v) => n + 128 + v.content.length, 0), 0)
const parsed = new Parsed<Made[]>(4 * 1024 * 1024, sizeOf)

function inChats(chats: Makers['chats']): Made[] {
  return chats.flatMap(chat => parsed.get(chat.chatId, chat, () => {
    const { chatId, answers, versions } = chat
    const when = new Map(answers.map((a) => [a.id, a.createdAt]))
    const { items } = findItems(answers.map((a) => ({ ...a, role: 'assistant', state: a.ended ? 'done' : 'stopped' }) as unknown as Message), null, versions)
    const own = new Set(answers.filter((a) => !a.copied).map((a) => a.id))
    // what came from another chat is listed there, as long as that exists
    const isHere = ({ held, messageId }: Version) => (held ? (held.gone && held.changed && !!held.message) || (isBuilt({ id: held.creation }) && own.has(messageId)) : own.has(messageId))
    return items.filter((item) => isShown(item) && item.versions.some(isHere)).map((item) => {
      const last = item.versions.at(-1)!
      return { item, chatId, at: last.held?.at ?? when.get(last.messageId)! }
    })
  }))
}

/** Files of projects that a model wrote. */
const inProjects = (files: Makers['files']): Made[] =>
  files.map(({ projectId, chatId, at, ...file }) => {
    const item = itemOf(file, '')
    // plain words are no code
    return { item: /\.txt$/i.test(file.name) ? { ...item, kind: 'document' } : item, chatId: chatId ?? '', at, inFiles: projectId }
  })

interface Known { revision: string; found: Made[]; marks: Map<string, Mark> }
/** What was found the last time, to have something to show at once. For one project, or for all under ''. */
const before = new Map<string, Known>()

function find(projectId: string, current: () => boolean, chatCraftsOnly = false) {
  const linked: Offer[] = []
  return scan(
    (from) => call<Makers>('creations', { from, summary: true, projectId: projectId || null, chatCraftsOnly }),
    (first): Known => {
      linked.length = 0
      return { revision: first.revision, found: [], marks: new Map(first.marked.map((m) => [m.id, m])) }
    },
    (known, part) => {
      linked.push(...offers(part.chats))
      known.found.push(...inProjects(part.files))
      for (const item of inChats(part.chats)) known.found.push(item)
    },
    current,
  ).then(async (known) => {
    if (!known) return
    const chats = new Map<string, Made[]>()
    known.found = newest(known.found).filter(c => !known.marks.get(c.item.id)?.deleted)
    for (const c of known.found) {
      if (c.inFiles) continue
      const list = chats.get(c.chatId) ?? []
      list.push(c)
      chats.set(c.chatId, list)
    }
    known.found.push(...linkedCrafts(linked))
    // A standalone saved file needs no body to draw its card. Only read
    // candidates for exact equality or component detection, one at a time.
    for (const c of known.found) {
      if (!current()) return
      if (!c.inFiles) continue
      const candidates = chats.get(c.chatId)
      const component = /^(jsx|tsx)$/.test(c.item.language)
      c.duplicates = []
      if (!candidates && !component) continue
      const body = await contentOf(c)
      if (component) c.item.kind = itemOf({ id: c.item.id.slice(FILE.length), name: c.item.name! }, body).kind
      if (candidates) c.duplicates = matching(candidates, body)
    }
    return current() ? known : undefined
  })
}

/** Those that were not deleted, the pinned and the newest first. */
const all = ({ found, marks }: Known): Creation[] =>
  once(found
    .filter((c) => !marks.get(c.item.id)?.deleted)
    .map((c) => ({ ...c, pinned: !!marks.get(c.item.id)?.pinned, archived: !!marks.get(c.item.id)?.hidden })))
    .sort((a, b) => Number(b.pinned) - Number(a.pinned) || b.at - a.at)

/** Use the same current versions, ownership and deletion rules as the Creations page. */
export async function searchable(projectId: string, revision: string, current: () => boolean) {
  const cached = before.get(projectId)
  const known = cached?.revision === revision ? cached : await find(projectId, current)
  return known && all(known).filter(c => !c.play).map(({ item, chatId, at, archived, inFiles }) => {
    const { content, ref } = item.versions.at(-1)!
    return { id: item.id, title: titleOf(item), chatId, inFiles, updatedAt: at, archived, content, ref }
  })
}

export function useCreations(projectId = '') {
  const [, draw] = useState(0)
  const [looking, setLooking] = useState(true)
  // a chat that was answered, renamed or deleted
  const chats = useApp((s) => s.chats)
  // and a file that was changed or taken out
  const projects = useApp((s) => s.projects)
  useEffect(() => {
    let current = true
    setLooking(true)
    void attempt(find(projectId, () => current)).then((known) => {
      if (!current) return
      if (known) {
        before.set(projectId, known)
        draw((n) => n + 1)
      }
      setLooking(false)
    })
    return () => {
      current = false
    }
  }, [chats, projects, projectId])

  const known = before.get(projectId)
  const mark = async (id: string, change: Change) => {
    if ((await attempt(call('creation_mark', { id, ...change }).then(() => true))) === null) return
    // it may be listed on both pages
    for (const { marks } of before.values()) marks.set(id, { ...(marks.get(id) ?? { id, pinned: false, hidden: false }), ...change })
    draw((n) => n + 1)
  }
  const there = known ? all(known) : []
  return { all: there.filter((c) => !c.archived), archived: there.filter((c) => c.archived), looking: looking && !known?.found.length, mark }
}

const inventories = new Inventory<Known>(2, value => sizeOf(value.found) + 128 * value.marks.size)

/** A project model already has its project files, so only scan Crafts from chat answers. */
function inventory(projectId: string, current: () => boolean) {
  return inventories.get(projectId, current, () => call<string>('creations', { from: 0, revisionOnly: true }),
    here => find(projectId, here, !!projectId))
}

/** Tells the core what there is, for a model that looks for something. */
export function useAnswering() {
  useEffect(() => {
    let mounted = true
    const answer = ({ ask, projectId, whole }: Wanted) => {
      // Project inventory is the preflight request (SHORT), not a whole Craft read (PATIENCE).
      const until = performance.now() + (projectId && !whole ? 5_000 : 20_000)
      const current = () => mounted && performance.now() < until
      const about = ({ item, chatId, at, pinned, archived, inFiles }: Creation) => ({
        id: item.id, name: titleOf(item), named: !!item.name, kind: whatIs(item), is: item.kind, language: item.language, chatId, projectId: inFiles, at, pinned, archived,
        shared: item.versions.some((v) => v.held), content: item.id === whole ? item.versions.at(-1)!.content : null,
      })
      void attempt((async () => {
        while (current()) {
          const known = await inventory(projectId ?? '', current)
          // in its project, a file is found among the files already
          if (!known || !current()) return
          const rows = all(known).filter(c => !c.play && (!projectId || !c.inFiles))
          const selected = rows.find(c => c.item.id === whole && c.inFiles)
          const content = selected && await contentOf(selected)
          if (!current()) return
          const accepted = await call<boolean | null>('creations_found', { ask, revision: known.revision,
            all: rows.map(c => selected === c ? { ...about(c), content } : about(c)) })
          if (accepted !== false) return
        }
      })())
    }
    makers.add(answer)
    return () => {
      mounted = false
      makers.delete(answer)
    }
  }, [])
}

/** Opens it where it is kept. `project` when that is chosen on the page of a project, so that is where "back" leads. */
export function openMade({ item, chatId, inFiles }: Pick<Creation, 'item' | 'chatId' | 'inFiles'>, project?: string) {
  if (inFiles) return openProject(inFiles, item.id.slice(FILE.length), !project)
  void openCreation(chatId, item.versions.at(-1)!.ref, project)
}

/** What a creation says now, as the core keeps it. A linked file is a copy, so it must not go by the id of the file. */
async function contentOf({ item, inFiles }: Made) {
  return inFiles ? call<string>('file_words', { id: item.id.slice(FILE.length) }) : item.versions.at(-1)!.content
}

export const copyOf = async (c: Creation) => {
  const { item, inFiles } = c
  return { id: inFiles ? `${item.id.slice(FILE.length)}/0` : item.id, name: titleOf(item), kind: item.kind, language: item.language, content: await contentOf(c) }
}
