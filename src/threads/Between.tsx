// What the chats of a project say to each other: a thread asks the chat that gave it its job, that one decides, results
// come back, and words of one go along with a question in another. None of it is for the person, so all that stands in
// the chat is one closed line. Opened, it says who said what to whom, and why.

import { useState, type ReactNode } from 'react'
import { value } from '../steps/field'
import { openChat, reach, show, useApp } from '../store'
import { text } from '../text'
import type { Message } from '../types'
import { Icon } from '../ui/Icon'
import './threads.css'

const t = text.threads.between

interface Said {
  key: string
  /** Who said it to whom, in a sentence. */
  who: string
  /** Null when it only says that something happened. */
  words: string | null
  chat: string
  /** Leads to the place where it was said. Without it, to the chat. */
  onOpen?: () => void
}

/** The way to another chat, while that exists. */
function Way({ said }: { said: Said }) {
  const there = useApp((s) => s.chats.some((c) => c.id === said.chat))
  return there && <button type="button" className="quiet" aria-label={t.openOf(said.who)} onClick={said.onOpen ?? (() => void openChat(said.chat))}>{t.open}</button>
}

export function Closed({ line, why, all = [], children }: { line: string; why: string; all?: Said[]; children?: ReactNode }) {
  const [open, setOpen] = useState(false)
  return (
    <div className="between" role="group" aria-label={line}>
      <button type="button" className="between-line" aria-expanded={open} onClick={() => setOpen(!open)}>
        <Icon name="speech" /><span>{line}</span><Icon name={open ? 'down' : 'right'} size={16} />
      </button>
      {open && (
        <div className="between-more">
          {all.map((x) => (
            <div key={x.key}>
              <header><b>{x.who}</b><Way said={x} /></header>
              {x.words && <p>{x.words}</p>}
            </div>
          ))}
          {children}
          <small className="muted">{why}</small>
        </div>
      )}
    </div>
  )
}

const nameOf = (main: boolean, title: string) => (main ? t.main : t.named(title))

/** Threads that could not go on by themselves. The answer below decides for them. */
export function Wondering({ m }: { m: Message }) {
  const lines = m.body.split('\n')
  const all = m.brings.map((b, n) => ({ key: b.thread, who: t.askedHere(b.name), words: lines[n]?.replace(`${b.name}: `, '') ?? null, chat: b.thread }))
  return <Closed line={t.wonders(all.length)} why={t.wondersWhy} all={all} />
}

/** What the chat above decided for this thread. */
export function Decided({ m }: { m: Message }) {
  const by = m.brings[0]
  const above = useApp((s) => s.chats.find((c) => c.id === by?.thread))
  const who = nameOf(above?.main ?? true, above?.title ?? by?.name ?? '')
  if (!m.body) return <Closed line={t.nobody} why={t.nobodyWhy} />
  return <Closed line={t.decided(who)} why={t.decidedWhy} all={[{ key: m.id, who: t.answeredHere(who), words: m.body, chat: by?.thread ?? '' }]} />
}

/** What this chat was told since its last question. */
export function Told({ m }: { m: Message }) {
  if (!m.told.length) return null
  const all = m.told.map((x) => ({ key: x.messageId + x.words, who: t.toldHere(nameOf(x.main, x.title)), words: x.words, chat: x.chatId }))
  const [first, ...others] = [...new Set(m.told.map((x) => nameOf(x.main, x.title)))]
  return <Closed line={t.told(others.length ? null : first!)} why={t.toldWhy} all={all} />
}

/** An answer that ended with a question to the chat above. */
export function Asked({ m, last }: { m: Message; last: boolean }) {
  const above = useApp((s) => s.chats.find((c) => c.id === s.chats.find((x) => x.id === m.chatId)?.parent))
  const waits = useApp((s) => !!s.chats.find((c) => c.id === m.chatId)?.asks) && last
  const all = m.steps.filter((s) => s.tool === 'ask_coordinator' && s.state === 'done')
  if (!all.length) return null
  const who = nameOf(above?.main ?? true, above?.title ?? '')
  return (
    <Closed
      line={waits ? t.askedWaits(who) : t.asked(who)} why={waits ? t.askedWaitsWhy : t.askedWhy}
      all={all.map((s) => ({ key: s.id, who: t.askedBy(who), words: String(value(s, 'question') ?? ''), chat: above?.id ?? '' }))}
    />
  )
}

/** The threads whose results came with a question. */
export function Back({ m }: { m: Message }) {
  if (!m.brings.length) return null
  const all = m.brings.map((b) => ({ key: b.thread, who: b.answer ? t.cameBack(b.name) : t.notDone(b.name), words: null, chat: b.thread }))
  return <Closed line={t.back(m.brings.length, m.brings.filter((b) => !b.answer).length)} why={t.backWhy} all={all} />
}

/** Words of other conversations that went to the model with the question. */
export function Found({ m }: { m: Message }) {
  const chats = useApp((s) => s.chats)
  const there = m.found.filter((f) => chats.some((c) => c.id === f.chatId))
  if (!there.length) return null
  const all = there.map((f, n) => {
    const name = nameOf(f.main, chats.find((c) => c.id === f.chatId)!.title)
    return {
      key: `${f.messageId} ${n}`, who: f.byPerson ? t.youIn(name) : t.answerIn(name), words: f.excerpt.trim(), chat: f.chatId,
      onOpen: () => void reach(f.chatId, (open) => show(open, { ...f, query: '' })),
    }
  })
  return <Closed line={t.found(new Set(there.map((f) => f.chatId)).size)} why={t.foundWhy} all={all} />
}
