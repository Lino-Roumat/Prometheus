import { useMemo, useState } from 'react'
import { chosenModel } from '../chosen'
import { isFile } from '../files/item'
import { useAsked } from '../panel/home'
import type { Item } from '../panel/items'
import { withParts } from '../panel/pointed'
import { usePanel } from '../panel/state'
import { useApp } from '../store'
import { text } from '../text'
import { Button } from '../ui/parts'
import { keepIn } from './keep'
import { keysIn, withTouch } from './touch'

const t = text.share

/** Puts buttons for the keys of a game into it. A model is only asked when we can't tell which keys these are. */
export function AddTouch({ item, code, page, title, onDone }: { item: Item; code: string; page: string; title: string; onDone?: () => void }) {
  const after = useMemo(() => withTouch(code, keysIn(page)), [code, page])
  const [busy, setBusy] = useState(false)
  const { ask } = usePanel()
  const asked = useAsked(item)
  const model = useApp(chosenModel)
  const writing = useApp((s) => !!s.open && s.busy.includes(s.open.chat.id))
  const add = async () => {
    setBusy(true)
    const done = after
      ? await keepIn({ item, before: code, after, asked: t.keysAsked(title), said: t.keysSaid })
      : !!model && (await ask(withParts(t.keysWords, [], asked, isFile(item)), model))
    if (done) onDone?.()
    setBusy(false)
  }
  return <Button disabled={busy || writing || (!after && !model)} onClick={() => void add()}>{t.keysAdd}</Button>
}
