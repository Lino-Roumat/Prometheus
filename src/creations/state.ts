// Everything models made in any chat. The core hands over the answers, and the same search as in a chat finds
// what is in them, so there is only one idea of what a creation is.

import { useEffect, useState } from 'react'
import { call } from '../host'
import { findItems, type Item, type Version } from '../panel/items'
import { titleOf, whatIs } from '../panel/Card'
import { scan } from './scan'
import { newest } from './newest'
import { once } from './once'
import { makers } from '../ears'
import { FILE, itemOf } from '../files/item'
import { openCreation } from '../panel/state'
import { attempt, openProject, useApp } from '../store'
import type { Held, Wanted } from '../links/types'
import type { Message } from '../types'

export interface Creation {
  item: Item
  /** Empty for a file of a project whose chat is gone. */
  chatId: string
  /** The project, when it is one of its files. Then it is a craft and a project file at once. */
  inFiles?: string
  /** When its last version was written. */
  at: number
  pinned: boolean
  archived: boolean
}
type Made = Omit<Creation, 'pinned' | 'archived'>
/** `hidden` is in the archive, `deleted` out of every list. */
interface Mark { id: string; pinned: boolean; hidden: boolean; deleted?: boolean }
type Change = Partial<Omit<Mark, 'id'>>
interface Makers {
  revision: string
  /** `copied` is only there because a change needs it. It is listed in the chat it was copied from. */
  chats: { chatId: string; answers: (Pick<Message, 'id' | 'body' | 'createdAt' | 'steps'> & { copied: boolean; ended: boolean })[]; versions: Held[] }[]
  marked: Mark[]
  files: { id: string; name: string; content: string; at: number; projectId: string; chatId: string | null }[]
  next: number | null
}

/** Code without a name of its own is only an example now and then. Everything else that a model makes is listed. */
const isShown = (item: Item) => item.kind !== 'code' || (item.named && !!item.name)

function inChats(chats: Makers['chats']): Made[] {
  return chats.flatMap(({ chatId, answers, versions }) => {
    const when = new Map(answers.map((a) => [a.id, a.createdAt]))
    const { items } = findItems(answers.map((a) => ({ ...a, role: 'assistant', state: a.ended ? 'done' : 'stopped' }) as unknown as Message), null, versions)
    const own = new Set(answers.filter((a) => !a.copied).map((a) => a.id))
    // what came from another chat is listed there, as long as that exists
    const isHere = ({ held, messageId }: Version) => (held ? held.gone && held.changed && !!held.message : own.has(messageId))
    return items.filter((item) => isShown(item) && item.versions.some(isHere)).map((item) => {
      const last = item.versions.at(-1)!
      return { item, chatId, at: last.held?.at ?? when.get(last.messageId)! }
    })
  })
}

/** Files of projects that a model wrote. */
const inProjects = (files: Makers['files']): Made[] =>
  files.map(({ projectId, chatId, at, ...file }) => {
    const item = itemOf(file, file.content)
    // plain words are no code
    return { item: /\.txt$/i.test(file.name) ? { ...item, kind: 'document' } : item, chatId: chatId ?? '', at, inFiles: projectId }
  })

interface Known { revision: string; found: Made[]; marks: Map<string, Mark> }
/** What was found the last time, to have something to show at once. For one project, or for all under ''. */
const before = new Map<string, Known>()

function find(projectId: string, current: () => boolean) {
  return scan(
    (from) => call<Makers>('creations', { from, projectId: projectId || null }),
    (first): Known => ({ revision: first.revision, found: inProjects(first.files), marks: new Map(first.marked.map((m) => [m.id, m])) }),
    (known, part) => {
      for (const item of inChats(part.chats)) known.found.push(item)
    },
    current,
  ).then((known) => known && { ...known, found: once(known.found) })
}

/** Those that were not deleted, the pinned and the newest first. */
const all = ({ found, marks }: Known): Creation[] =>
  newest(found)
    .filter((c) => !marks.get(c.item.id)?.deleted)
    .map((c) => ({ ...c, pinned: !!marks.get(c.item.id)?.pinned, archived: !!marks.get(c.item.id)?.hidden }))
    .sort((a, b) => Number(b.pinned) - Number(a.pinned) || b.at - a.at)

/** Use the same current versions, ownership and deletion rules as the Creations page. */
export async function searchable(projectId: string, revision: string, current: () => boolean) {
  const cached = before.get(projectId)
  const known = cached?.revision === revision ? cached : await find(projectId, current)
  return known && all(known).map(({ item, chatId, at, archived, inFiles }) => {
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

/** Tells the core what there is, for a model that looks for something. */
export function useAnswering() {
  useEffect(() => {
    let mounted = true
    const answer = ({ ask, projectId, whole }: Wanted) => {
      const until = performance.now() + 20_000 // the core stops waiting after PATIENCE
      const current = () => mounted && performance.now() < until
      const about = ({ item, chatId, at, pinned, archived, inFiles }: Creation) => ({
        id: item.id, name: titleOf(item), named: !!item.name, kind: whatIs(item), is: item.kind, language: item.language, chatId, projectId: inFiles, at, pinned, archived,
        shared: item.versions.some((v) => v.held), content: item.id === whole ? item.versions.at(-1)!.content : null,
      })
      void attempt(find(projectId ?? '', current)).then((known) => {
        // in its project, a file is found among the files already
        if (known && current()) void attempt(call('creations_found', { ask, all: all(known).filter((c) => !projectId || !c.inFiles).map(about) }))
      })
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
export const copyOf = ({ item, inFiles }: Creation) => ({ id: inFiles ? `${item.id.slice(FILE.length)}/0` : item.id, name: titleOf(item), kind: item.kind, language: item.language, content: item.versions.at(-1)!.content })
