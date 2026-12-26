import { useEffect, useRef, useState } from 'react'
import { call } from '../host'
import { attempt, get, set, show } from '../store'
import { text } from '../text'
import type { Message, OpenChat, SearchHit } from '../types'
import { Button, Dialog, IconButton } from '../ui/parts'

const t = text.search
const dismiss = () => set({ hit: undefined })
const fold = (s: string) => s.normalize('NFD').replace(/\p{M}/gu, '').toLowerCase()

/** Keep the indexed words visible even if the message is folded or rendered as a card. */
function Marked({ hit }: { hit: SearchHit }) {
  const terms = fold(hit.query).match(/[\p{L}\p{N}]+/gu) ?? []
  const prefix = terms.pop()
  const exact = new Set(terms)
  return hit.excerpt.split(/([\p{L}\p{N}\p{M}]+)/u).map((part, i) => {
    const word = fold(part)
    return exact.has(word) || (prefix && word.startsWith(prefix)) ? <mark key={i}>{part}</mark> : part
  })
}

export function Excerpt({ hit }: { hit: SearchHit }) {
  return (
    <div className="search-hit" data-match={hit.messageId}>
      <span><Marked hit={hit} /></span>
      <IconButton icon="close" label={text.close} onClick={dismiss} />
    </div>
  )
}

type Line = Pick<Message, 'id' | 'role' | 'body'>

/** The real chat stays open underneath, with its draft and any running answer. */
export function Preview({ hit, busy }: { hit: SearchHit; busy: boolean }) {
  const [lines, setLines] = useState<Line[]>()
  const [switching, setSwitching] = useState(false)
  const match = useRef<HTMLDivElement>(null)
  useEffect(() => {
    let old = false
    void attempt(call<Line[]>('preview_version', { id: hit.messageId })).then((rows) => {
      if (old) return
      if (rows) setLines(rows)
      else dismiss()
    })
    return () => { old = true }
  }, [hit])
  useEffect(() => { match.current?.scrollIntoView({ block: 'center' }) }, [lines])
  const resume = async () => {
    setSwitching(true)
    const open = await attempt(call<OpenChat>('show_version', { id: hit.messageId }))
    if (get().hit !== hit) return
    if (open) show(open, { ...hit, preview: false })
    else setSwitching(false)
  }
  return (
    <Dialog title={t.earlier} onClose={dismiss} className="search-preview" locked={switching}>
      <h2>{t.earlier}</h2>
      <p className="muted">{busy ? t.wait : t.about}</p>
      <div className="preview-lines" tabIndex={0}>
        {!lines && <p>{t.loading}</p>}
        {lines?.map((m) => (
          <div key={m.id}>
            <small className="muted">{m.role === 'user' ? t.you : t.reply}</small>
            {m.id === hit.messageId && <div ref={match} className="search-hit"><span><Marked hit={hit} /></span></div>}
            <p>{m.body}</p>
          </div>
        ))}
      </div>
      <div className="actions">
        <Button disabled={switching} onClick={dismiss}>{t.back}</Button>
        <Button kind="main" disabled={!lines || busy || switching} onClick={() => void resume()}>{t.resume}</Button>
      </div>
    </Dialog>
  )
}
