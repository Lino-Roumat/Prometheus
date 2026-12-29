// What the model reads right now: the question with all that goes along, a message from another conversation, or what
// its last steps brought.

import { TO_DO } from '../agent/ToDo'
import { kindOf } from '../steps/kinds'
import { text } from '../text'
import type { Chat, Message, Step } from '../types'

const t = text.chat.reads
const { main, named } = text.threads.between

/** How a conversation is called in the middle of a sentence. */
const nameOf = (c: Pick<Chat, 'main' | 'title'>) => (c.main ? main : named(c.title))
const namesOf = (ids: string[], chats: Chat[]) => [...new Set(ids)].flatMap((id) => chats.filter((c) => c.id === id).map(nameOf))

const FILES = ['read_file', 'read_project_file']

/** What the last steps brought. All that were asked for together are read together. */
function brought(steps: Step[]): string {
  const last = steps.filter((s) => s.round === steps.at(-1)!.round)
  // ticking something off is nothing to read, when there is more
  const round = last.filter((s) => s.tool !== TO_DO)
  if (!round.length) return t.steps
  if (round.every((s) => s.state === 'refused')) return t.no
  if (round.every((s) => s.state === 'failed')) return t.wrong
  const done = round.filter((s) => s.state === 'done')
  const names = new Set(done.map((s) => kindOf(s).reads?.(s)))
  const [one] = names
  if (names.size === 1 && one) return one
  if (done.every((s) => FILES.includes(s.tool))) return t.many(names.size)
  return done.every((s) => kindOf(s).reads || kindOf(s).mood === 'search') ? t.found : t.result(round.length)
}

/** What goes to the model with the question. `files` is how many the project has. */
function withQuestion(q: Message, others: string[], files: number, chats: Chat[]): string {
  const from = q.brings.map((b) => chats.find((c) => c.id === b.thread) ?? { main: false, title: b.name }).map(nameOf)
  const things: string[] = []
  switch (q.writtenBy) {
    case 'results': things.push(t.results(from)); break
    case 'questions': things.push(t.asked(from)); break
    // nobody could answer, so it goes on with what it has
    case 'reply': things.push(q.body && from[0] ? t.reply(from[0]) : t.job); break
    case 'answers': things.push(t.answers); break
    case 'job': things.push(t.job); break
    case 'asked': things.push(t.request); break
    default: if (q.body.trim()) things.push(t.message)
  }
  if (q.skill) things.push(t.skill(q.skill.name))
  // a linked conversation comes as a file
  const linked = q.files.filter((f) => f.link?.chat)
  const own = q.files.filter((f) => !f.link?.chat)
  if (own.length) things.push(t.files(own.map((f) => f.name)))
  // they stay the same later on
  if (files && !q.parentId) things.push(t.project(files))
  const talk = [...new Set([...linked.map((f) => named(f.name)), ...others])]
  things.push(...(talk.length > 2 ? [t.chats(talk.length)] : talk))
  return t.all(things.length ? things : [t.message])
}

/** `from` are the other chats whose words are new to the model now, and `q` is the question it answers. */
export function reads(m: Message, q: Message | undefined, from: string[], files: number, chats: Chat[]): string {
  const others = namesOf(from, chats)
  if (m.steps.length || m.body) return others.length ? t.told(others) : m.steps.length ? brought(m.steps) : t.all([t.message])
  return q ? withQuestion(q, others, files, chats) : t.all([t.message])
}
