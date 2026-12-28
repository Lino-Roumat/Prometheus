// What the person does with skills. The core owns them; `skills` in the store is what the screen knows.

import { useSyncExternalStore } from 'react'
import { changeDraft } from '../chat/drafts'
import { discardSetup } from '../chat/setupDraft'
import { call } from '../host'
import { attempt, get, goTo, notify, set, useApp, type State } from '../store'
import { text } from '../text'
import type { Model } from '../types'
import type { IconName } from '../ui/Icon'
import type { Found, Needs, Shelf, Skill } from './types'

/** The names in core/skills/list.json that are other ones here. */
const ICONS: Record<string, IconName> = {
  flame: 'flame', bulb: 'bulb', list: 'list', book: 'read', pen: 'pen', megaphone: 'megaphone', mammoth: 'short', palette: 'palette', wand: 'wand', bug: 'bug',
  flask: 'flask', check: 'check', search: 'search', doc: 'file', table: 'table', slides: 'slides', page: 'file', game: 'game',
}
export const iconOf = (s: { icon?: string }): IconName => ICONS[s.icon ?? ''] ?? 'cap'
export const makerOf = (s: Skill): string => (s.origin.is === 'own' ? text.skills.yours : s.maker)

/** Those that a person looks for, the ones that begin with it first, then those used last. */
export function matching(all: Skill[], words: string): Skill[] {
  const wanted = words.trim().toLowerCase().replace(/^\//, '')
  const rank = (s: Skill) => (s.name.startsWith(wanted) ? 0 : 1)
  return all.filter((s) => `${s.name} ${s.about} ${s.maker}`.toLowerCase().includes(wanted)).sort((a, b) => rank(a) - rank(b) || b.usedAt - a.usedAt || a.name.localeCompare(b.name))
}

/** A skill may fill half of what a model can hold, like in core/src/skills/command.rs. */
export function tooLongFor(s: { tokens: number; shortTokens?: number | null }, m: Model | null): boolean {
  const size = m?.place === 'local' ? s.shortTokens ?? s.tokens : s.tokens
  return !!m?.memory && size > m.memory / 2
}

/** What is missing in a chat before a skill can work there. */
export const missing = (needs: Needs, folder: boolean, programs: boolean): boolean => (needs === 'folder' ? !folder : needs === 'programs' ? !(folder && programs) : false)

// ---- what is open over the page of the skills

export type Shown =
  | { is: 'get' }
  | { is: 'one'; id: string }
  /** Without a skill, a new one. */
  | { is: 'form'; id?: string }
  | { is: 'newer'; id: string }

let shown: Shown | null = null
const watchers = new Set<() => void>()
export function open(what: Shown | null) {
  shown = what
  watchers.forEach((w) => w())
}
export const useShown = () => useSyncExternalStore((w) => (watchers.add(w), () => watchers.delete(w)), () => shown)

/** The page of the skills, with something open over it. */
export function openSkills(what: Shown | null = null) {
  goTo('skills')
  open(what)
}

// ---- changes

const put = (s: Skill) => set({ skills: get().skills.some((o) => o.id === s.id) ? get().skills.map((o) => (o.id === s.id ? s : o)) : [...get().skills, s] })

export async function change(id: string, what: Partial<Pick<Skill, 'on' | 'alone' | 'stays'>>): Promise<boolean> {
  const s = await attempt(call<Skill>('change_skill', { id, ...what }))
  if (s) put(s)
  return !!s
}

export async function remove(id: string) {
  if (await attempt(call('delete_skill', { id }).then(() => true))) set({ skills: get().skills.filter((s) => s.id !== id) })
}

/** Gets some of those that were looked at. With `instead`, that skill becomes the one that was looked at. */
export async function take(look: string, all: number[], instead?: string): Promise<Skill[] | null> {
  const got = await attempt(call<Skill[]>('get_skills', { look, all, instead: instead ?? null }))
  got?.forEach(put)
  return got
}

export interface Written {
  name: string
  when: string
  words: string
}

/** Saves one of the person's own. `step` is the one that showed it in a chat. */
export async function write(id: string | null, w: Written, step?: string): Promise<Skill | null> {
  const s = await attempt(call<Skill>('write_skill', { id, ...w, step: step ?? null }))
  if (s) put(s)
  return s
}

export const lookFor = (what: { link: string } | { name: string; data: string }) => call<Shelf>('look_for_skills', what)
export const ready = () => call<Shelf>('skill_shelf')

/** All that comes with one, because it sends the model there. */
export function together(all: Found[], n: number): number[] {
  const out = [n]
  for (const at of out) for (const name of all[at]!.leads) {
    const next = all.findIndex((f) => f.name === name)
    if (next >= 0 && !out.includes(next) && !all[next]!.have) out.push(next)
  }
  return out
}

/** Begins a new chat with its command. `step` is the one that showed a skill that is not saved yet. */
export function use(name: string, step?: string) {
  void discardSetup().catch(notify)
  changeDraft('new', ({ words, files }) => ({ words: `/${name} ${words.replace(/^\/\S*\s*/, '')}`, files, skill: step }))
  goTo('home')
}

/** The kinds of skill that can be written in a chat are taught by one of them. */
export const writer = (s: State) => s.skills.find((k) => k.name === 'skill-creator' && k.on) ?? null
export const useSkill = (id: string) => useApp((s) => s.skills.find((k) => k.id === id) ?? null)
