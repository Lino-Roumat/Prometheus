import { useState } from 'react'
import { call } from '../host'
import { deleteChat } from '../sidebar/change'
import { answered, attempt, get, refreshOpen, useApp } from '../store'
import { text } from '../text'
import type { GoingKind } from '../text/going'
import type { Message, OpenChat } from '../types'
import { Button, Dialog, Switch } from '../ui/parts'

const t = text.going

/** What goes, last to first, and what to do once the person said yes. */
interface Going {
  kind: GoingKind
  messages: Message[]
  then: () => Promise<unknown>
}

const isChanged = (m: Message) => !!m.changes && m.changes.state !== 'undone'

/** Takes back what these answers changed in the project, the newest first. False when something could not be. */
async function undoAll(messages: Message[]): Promise<boolean> {
  for (const m of messages.filter(isChanged)) {
    const done = await attempt(call<{ failed?: string[] }>('undo_changes', { id: m.id, back: false, edited: 'keep' }))
    if (done && !done.failed?.length) continue
    await refreshOpen(m.chatId)
    return false
  }
  return true
}

function Sure({ going, onClose }: { going: Going; onClose: () => void }) {
  const [undo, setUndo] = useState(false)
  const [working, setWorking] = useState(false)
  const words = t.rows[going.kind]
  const go = async () => {
    setWorking(true)
    if (!undo || (await undoAll(going.messages))) await going.then()
    onClose()
  }
  return (
    <Dialog title={words.title} onClose={onClose} locked={working}>
      <h2>{words.title}</h2>
      <p className="muted">{words.about}</p>
      {going.messages.some(isChanged) && (
        <div className="going-files">
          <div><b>{t.changed}</b><small className="muted">{t.changedAbout}</small></div>
          <Switch label={t.changed} on={undo} disabled={working} onChange={setUndo} />
        </div>
      )}
      <div className="actions">
        <Button disabled={working} onClick={onClose}>{text.cancel}</Button>
        <Button kind="danger" autoFocus disabled={working} onClick={() => void go()}>{words.yes}</Button>
      </div>
    </Dialog>
  )
}

/** Asks before something goes that the person may still want. `dialog` has a place in what is drawn. */
export function useGoing(m: Message) {
  const all = useApp((s) => s.open?.messages) ?? []
  const [going, setGoing] = useState<Going | null>(null)
  const after = all.slice(all.findIndex((o) => o.id === m.id) + 1).reverse()
  const ask = (kind: GoingKind, messages: Message[], then: Going['then']) => setGoing({ kind, messages, then })

  const remove = () => {
    const chat = get().chats.find((c) => c.id === m.chatId)
    if (!m.parentId && chat) return ask('whole', after, () => deleteChat(chat))
    ask(after.length > 1 ? 'more' : 'one', after, async () => {
      const open = await attempt(call<OpenChat>('delete_message', { id: m.id }))
      if (open) answered(open)
    })
  }
  /** Goes on at once when only the answer itself gives way to the new one. */
  const replace = (then: Going['then']) => {
    const mine = m.role === 'user'
    const messages = mine ? after : [...after, m]
    const more = messages.length > 1
    if (!more && !messages.some(isChanged)) return void then()
    ask(mine ? (more ? 'editMore' : 'edit') : more ? 'againMore' : 'again', messages, then)
  }
  const bringBack = () => {
    const then = async () => {
      const open = await attempt(call<OpenChat>('bring_back', { id: m.id }))
      if (open) answered(open)
    }
    isChanged(m) ? ask('back', [m], then) : void then()
  }
  return { remove, replace, bringBack, dialog: going && <Sure going={going} onClose={() => setGoing(null)} /> }
}
