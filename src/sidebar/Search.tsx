import { useLayoutEffect, useRef, useState } from 'react'
import { isAway } from '../archive/listed'
import { asProblem, call } from '../host'
import { onPhone } from '../phone/on'
import { projectOf } from '../projects/state'
import { openChat, reach, show, useApp } from '../store'
import { explain, text } from '../text'
import type { Found } from '../types'
import { Dialog, FindBox, IconButton } from '../ui/parts'

/** The project of a chat that was found and when it was used, where there is room for it, and whether it was put away. */
function Where({ id }: { id: string }) {
  const chat = useApp((s) => s.chats.find((c) => c.id === id))
  const away = useApp((s) => !!chat && isAway(s, chat))
  const project = useApp((s) => projectOf(s, chat?.projectId))
  if (!chat || (!onPhone && !away)) return null
  return <small className="where">{(onPhone ? [project?.name, text.projects.when(chat.updatedAt), away && text.archive.is] : [text.archive.is]).filter(Boolean).join(', ')}</small>
}

export function Search({ onClose }: { onClose: () => void }) {
  const [words, setWords] = useState('')
  const [found, setFound] = useState<Found[] | null>(null)
  const [failure, setFailure] = useState('')
  const [retry, setRetry] = useState(0)
  const submitted = useRef(false)
  const change = (value: string) => {
    submitted.current = false
    setFailure('')
    setFound(null)
    setWords(value)
  }
  const go = (f: Found) => {
    onClose()
    if (!f.messageId) return void openChat(f.chatId)
    // an answer that is being written again is found by the words of the one before, which isn't on screen now
    void reach(f.chatId, (open) => show(open, open.messages.some((m) => m.id === f.messageId) ? { ...f, query: words } : undefined))
  }
  // Invalidate both the results and any queued Enter as soon as the input changes.
  useLayoutEffect(() => {
    if (!words.trim()) return
    let old = false
    const wait = setTimeout(async () => {
      try {
        const rows = await call<Found[]>('search', { text: words })
        if (old) return
        if (submitted.current && rows[0]) go(rows[0])
        else setFound(rows)
      } catch (e) {
        if (!old) {
          submitted.current = false
          setFailure(explain(asProblem(e)).text)
        }
      }
    }, 120)
    return () => {
      old = true
      clearTimeout(wait)
    }
  }, [words, retry])
  const submit = () => {
    if (found?.[0]) go(found[0])
    else if (!found && words.trim()) {
      submitted.current = true
      if (failure) {
        setFailure('')
        setRetry((n) => n + 1)
      }
    }
  }
  return (
    <Dialog title={text.search.title} onClose={onClose} className="search" typing>
      <form onSubmit={(e) => { e.preventDefault(); submit() }}>
        {onPhone && <IconButton icon="back" size={22} label={text.phone.back} onClick={onClose} />}
        <FindBox typing label={text.search.placeholder} value={words} onChange={change} />
      </form>
      {failure && <div className="results"><p role="alert">{failure}</p></div>}
      {found && (
        <div className="results">
          {found.map((f) => (
            <button key={f.chatId} type="button" className="item" onClick={() => go(f)}>
              <span>{f.title}{f.excerpt && <small>{f.excerpt}</small>}<Where id={f.chatId} /></span>
            </button>
          ))}
          {!found.length && <p className="muted">{text.search.none}</p>}
        </div>
      )}
    </Dialog>
  )
}
