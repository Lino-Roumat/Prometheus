import { useState } from 'react'
import type { Item } from '../panel/items'
import { useApp } from '../store'
import { text } from '../text'
import { Button } from '../ui/parts'
import { keepIn } from './keep'
import { withNumbers, type Numbers } from './numbers'

const t = text.games

/** What the person set with the sliders of a game, and a way to keep it. */
export function Tried({ item, numbers, code, title }: { item: Item; numbers: Numbers; code: string; title: string }) {
  const [busy, setBusy] = useState(false)
  const chatId = useApp((s) => s.open?.chat.id)
  const writing = useApp((s) => !!chatId && s.busy.includes(chatId))
  const after = withNumbers(code, numbers)
  const all = Object.entries(numbers).map(([name, [, now]]) => t.one(name, now)).join(', ')
  if (!all || !after || after === code || !chatId) return null
  const keep = async () => {
    setBusy(true)
    if (!(await keepIn({ item, before: code, after, asked: t.keepAsk(title, all), said: t.keepSaid }))) setBusy(false)
  }
  return <div className="panel-note" role="status"><span>{t.tried(all)}</span><Button disabled={busy || writing} onClick={() => void keep()}>{t.keep}</Button></div>
}
