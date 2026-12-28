import { useState } from 'react'
import { chosenEffort, chosenModel } from '../chosen'
import { call } from '../host'
import { answered, attempt, get, useApp } from '../store'
import { text } from '../text'
import type { OpenChat } from '../types'
import { Button } from '../ui/parts'
import { swapOf, withNumbers, written, type Numbers } from './numbers'

const t = text.games

/** What the person set with the sliders of a game, and a way to keep it. Prometheus writes it into the game by itself,
 *  so it takes no time and no model has to be there. */
export function Tried({ numbers, code, title }: { numbers: Numbers; code: string; title: string }) {
  const [busy, setBusy] = useState(false)
  const chatId = useApp((s) => s.open?.chat.id)
  const writing = useApp((s) => !!chatId && s.busy.includes(chatId))
  const after = withNumbers(code, numbers)
  const swap = after && swapOf(code, after)
  const all = Object.entries(numbers).map(([name, [, now]]) => t.one(name, now)).join(', ')
  if (!all || !swap || !chatId) return null
  const keep = async () => {
    setBusy(true)
    const open = await attempt(call<OpenChat>('ready', { chatId, text: t.keepAsk(title, all), said: t.keepSaid(written(swap)), model: chosenModel(get())?.key ?? null, effort: chosenEffort(get()) }))
    if (open) answered(open)
    else setBusy(false)
  }
  return <div className="panel-note" role="status"><span>{t.tried(all)}</span><Button disabled={busy || writing} onClick={() => void keep()}>{t.keep}</Button></div>
}
