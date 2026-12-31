import { call } from '../host'
import { chosenEffort, chosenModel, webOn } from '../chosen'
import { answered, attempt, get, useApp } from '../store'
import { text } from '../text'
import { branch } from '../threads/state'
import { told } from '../steps/say'
import type { Message, OpenChat } from '../types'
import { CopyButton, IconButton } from '../ui/parts'
import { withSources } from '../web/sources'
import { useSources } from '../web/state'
import { usePopup } from '../ui/Popup'
import { AnswerSpeed } from './UsageCard'
import { useGoing } from './Going'
import type { MouseEvent } from 'react'

const t = text.chat

export async function again(messageId: string, words?: string, without?: string) {
  const model = chosenModel(get())
  if (!model) return
  const open = await attempt(call<OpenChat>('again', { messageId, text: words ?? null, without: without ?? null, model: model.key, effort: chosenEffort(get()), web: webOn(get()) }))
  if (open) answered(open)
  return open
}

/** These actions always belong to one real message, never to the whole visual group. */
export function useAnswerActions(m: Message, busy: boolean) {
  const menu = usePopup()
  const going = useGoing(m)
  const redo = () => going.replace(() => again(m.id))
  const alias = useApp(s => m.model && s.settings.aliases?.[m.model])
  const answer = told(m).answer
  const sources = useSources(m)
  const without = { busy, answer: (name: string) => going.replace(() => again(m.id, undefined, name)) }
  const contextMenu = (e: MouseEvent<HTMLElement>) => {
    if (!(e.target as Element).closest('dialog')) menu.open(e)
  }
  const items = (live: boolean, disclosure?: { open: boolean; toggle: () => void }, title?: string) => menu.render(<>
    <button className="item" onClick={() => void navigator.clipboard.writeText(window.getSelection()?.toString() || withSources(answer, sources))} disabled={!answer && menu.shown && !window.getSelection()?.toString()}>{text.copy}</button>
    {disclosure && <button className="item" onClick={disclosure.toggle}>{disclosure.open ? t.hideSteps : t.showSteps}</button>}
    {!live && <button className="item" disabled={busy} onClick={redo}>{t.again}</button>}
    {!live && <button className="item" onClick={() => void branch(m.id)}>{text.threads.branchHere}</button>}
  </>, title)
  return { m, busy, going, redo, alias, answer, sources, without, contextMenu, openMenu: menu.openAt, items }
}

export type AnswerActions = ReturnType<typeof useAnswerActions>

export function AnswerFooter({ m, busy, redo, alias, answer, sources }: AnswerActions) {
  return (
    <div className="under">
      {answer.trim() && <CopyButton value={withSources(answer, sources)} label={t.copyAnswer} />}
      <IconButton icon="redo" label={t.again} disabled={busy} onClick={redo} />
      <IconButton icon="branch" label={text.threads.branchHere} onClick={() => void branch(m.id)} />
      <AnswerSpeed usage={m.usage} />
      <small className="muted">{alias || m.modelName}</small>
    </div>
  )
}
