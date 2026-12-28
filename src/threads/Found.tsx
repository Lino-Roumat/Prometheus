import { reach, show, useApp } from '../store'
import { text } from '../text'
import type { Message } from '../types'
import './threads.css'

const t = text.threads

/** The other conversations whose words went to the model with the question, and the way to those words. */
export function Found({ m }: { m: Message }) {
  const chats = useApp((s) => s.chats)
  const there = m.found.filter((f) => chats.some((c) => c.id === f.chatId))
  if (!there.length) return null
  return (
    <div className="back-from found" role="group" aria-label={t.found}>
      <span className="muted">{t.found}</span>
      {there.map((f) => (
        <button key={f.chatId} type="button" className="chip" title={f.excerpt} onClick={() => void reach(f.chatId, (open) => show(open, { ...f, query: '' }))}>
          <span>{f.main ? t.main : chats.find((c) => c.id === f.chatId)?.title}</span>
        </button>
      ))}
    </div>
  )
}
