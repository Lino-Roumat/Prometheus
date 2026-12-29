import { useEffect, useMemo, useState } from 'react'
import { Tried } from '../games/Tried'
import { shell } from '../host'
import { onPhone } from '../phone/on'
import { chosenModel } from '../chosen'
import { attempt, useApp } from '../store'
import { text } from '../text'
import { Nano, type Mood } from '../ui/Nano'
import { Button } from '../ui/parts'
import { useCreation, type Trouble } from './creation'
import type { usePointing } from './ChangeBar'
import { useAsked } from './home'
import type { Item } from './items'
import { breaksOff, halfPage } from './half'
import { Drawn } from './Drawn'
import { onlyAbout } from './pointed'
import { usePanel } from './state'
import { isComponent, wholePage, withKept, type Page } from './page'

const t = text.panel
type Pointing = ReturnType<typeof usePointing>

/** On a phone the seal needs something that only some browsers have, see phone/src/seal.rs. */
const canSeal = !onPhone || 'trustedTypes' in window

/** In place of a page that can't be shown, or not yet. */
const Wait = ({ mood, words }: { mood: Mood; words: string }) => <div className="panel-wait"><Nano mood={mood} size={78} place="local" /><p>{words}</p></div>

/** Something in it went wrong, with a way to have the model repair it. */
function Repair({ item, trouble, lines, repairs }: { item: Item; trouble: Trouble; lines: string; repairs: boolean }) {
  const [asked, setAsked] = useState(false)
  const { ask } = usePanel()
  const title = useAsked(item)
  const chatId = useApp((s) => s.open?.chat.id)
  const busy = useApp((s) => !!chatId && s.busy.includes(chatId))
  const model = useApp(chosenModel)
  const line = lines.split('\n')[trouble.line - 1]?.trim().slice(0, 300) ?? ''
  const repair = async () => {
    if (!model) return
    setAsked(true)
    if (!(await ask(onlyAbout(t.repairAsk(title, trouble.words, line), title), model))) setAsked(false)
  }
  return (
    <div className="panel-note" role="status">
      <span>{t.trouble}<small>{trouble.words}</small></span>
      {repairs && <Button disabled={busy || asked || !model} onClick={() => void repair()}>{t.repair}</Button>}
    </div>
  )
}

/** One page, running where it can reach nothing. The seal itself is in core/src/preview.rs. */
function Running({ page, item, code, title, repairs, half, pointing: { frame, point, ready } }: { page: Page; item: Item; code: string; title: string; repairs: boolean; half: boolean; pointing: Pointing }) {
  const { kept, keeps, trouble, blocked, numbers, startOver } = useCreation(item.id, frame, point)
  const [address, setAddress] = useState<string | null>(null)
  useEffect(() => {
    if (!kept) return
    let current = true
    void attempt(shell<string>('preview', { page: withKept(page, kept) })).then((a) => current && setAddress(a))
    return () => {
      current = false
      setAddress(null)
    }
  }, [kept])
  // a half of it that doesn't work is no mistake to repair
  if (half && trouble) return <Wait mood="idle" words={t.stopped} />
  // a script that counts its own lines says nothing about the lines of a whole page
  const lines = trouble?.own && page.lines === page.html ? '' : page.lines
  return (
    <>
      {trouble && <Repair item={item} trouble={trouble} lines={lines} repairs={repairs} />}
      {repairs && <Tried item={item} numbers={numbers} code={code} title={title} />}
      <div className="page">
        {address && <iframe key={address} ref={frame} onLoad={ready} title={title} src={address} sandbox="allow-scripts allow-forms" referrerPolicy="no-referrer" allow="" />}
      </div>
      {(blocked || keeps) && (
        <p className="page-note">
          <span>{[blocked && t.wantsInternet, keeps && t.keeps].filter(Boolean).join(' ')}</span>
          {keeps && <button type="button" className="quiet" onClick={startOver}>{t.startOver}</button>}
        </p>
      )}
    </>
  )
}

/** Something that runs or is drawn. `repairs` when a model can be asked to mend it here. */
export function PageView({ items, item, version, title, repairs, pointing }: { items: Item[]; item: Item; version: number; title: string; repairs: boolean; pointing: Pointing }) {
  const { live, cut, content } = item.versions[version]!
  const half = live || (cut && breaksOff(item, content))
  const page = useMemo(() => (half ? halfPage(items, item, version) : wholePage(items, item, version)), [items, item, version, half])
  if (!canSeal) return <Wait mood="error" words={text.phone.cannotSeal} />
  if (!page) return live ? <Wait mood="run" words={t.pageSoon} /> : <Wait mood="idle" words={t.stopped} />
  if (half) return <Drawn page={page} title={title} />
  // the items are new ones each time the chat changes, and that alone must not open the page again
  return <Running key={page.marks + page.html} page={page} item={item} code={content} title={title} repairs={repairs} half={cut && (item.kind === 'diagram' || isComponent(item))} pointing={pointing} />
}
