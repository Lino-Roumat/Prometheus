// What the chats of a project say to each other: a thread asks the chat that gave it its job, that one decides, and the
// main chat tells others of a change.

import { value } from '../steps/field'
import { openChat, useApp } from '../store'
import { text } from '../text'
import type { Message } from '../types'
import './threads.css'

const t = text.threads

/** A chat by its name, and the way there while it exists. */
function Chip({ id, name }: { id: string; name: string }) {
  const there = useApp((s) => s.chats.some((c) => c.id === id))
  return there
    ? <button type="button" className="chip" onClick={() => void openChat(id)}><span>{name}</span></button>
    : <span className="chip"><span>{name}</span></span>
}

/** Threads need a decision before they can go on. Each has its question in a line of its own. */
export function Wondering({ m }: { m: Message }) {
  const lines = m.body.split('\n')
  return (
    <div className="between" role="group" aria-label={t.wonders}>
      <span className="muted">{t.wonders}</span>
      {m.brings.map((b, n) => <p key={b.thread}><Chip id={b.thread} name={b.name} /><span>{lines[n]?.replace(`${b.name}: `, '')}</span></p>)}
    </div>
  )
}

/** What the chat above decided for this thread. */
export function Decided({ m }: { m: Message }) {
  const by = m.brings[0]
  return (
    <div className="between" role="group" aria-label={t.decided}>
      <p>{by && <Chip id={by.thread} name={by.name} />}<span>{m.body || t.open}</span></p>
    </div>
  )
}

/** What this chat was told since its last question. */
export function Told({ m }: { m: Message }) {
  if (!m.told.length) return null
  return (
    <>
      {m.told.map((x) => {
        const label = t.told(x.main ? null : x.title)
        return (
          <div key={x.messageId + x.words} className="between" role="group" aria-label={label}>
            <p><Chip id={x.chatId} name={x.main ? t.main : x.title} /><span>{x.words}</span></p>
          </div>
        )
      })}
    </>
  )
}

/** An answer that ended with a question to the chat above. */
export function Asked({ m, last }: { m: Message; last: boolean }) {
  const above = useApp((s) => s.chats.find((c) => c.id === s.chats.find((x) => x.id === m.chatId)?.parent))
  const open = useApp((s) => !!s.chats.find((c) => c.id === m.chatId)?.asks)
  const all = m.steps.filter((s) => s.tool === 'ask_coordinator' && s.state === 'done')
  if (!all.length) return null
  return (
    <section className="asked-above" aria-label={text.threads.steps.asked}>
      <span className="muted">{!above || above.main ? t.askedMain : t.asked(above.title)}</span>
      {all.map((s) => <p key={s.id}>{String(value(s, 'question') ?? '')}</p>)}
      {last && open && <small className="muted">{t.comes}</small>}
    </section>
  )
}
