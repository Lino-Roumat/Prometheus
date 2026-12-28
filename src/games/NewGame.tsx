import { useId, useMemo, useState } from 'react'
import { chosenEffort, chosenModel } from '../chosen'
import { call } from '../host'
import { findItems } from '../panel/items'
import { showBeside } from '../panel/state'
import { answered, attempt, get, refreshChats } from '../store'
import { text } from '../text'
import type { OpenChat } from '../types'
import { Dialog, IconButton } from '../ui/parts'
import { meant, sprite } from '../../libraries/sprites'
import { pageOf, pictureOf, STARTERS, type Starter } from './starters'
import './games.css'

const t = text.games

/** Begins a chat with a game in it that works already. No model is needed for that. */
async function begin(kind: Starter): Promise<boolean> {
  const model = chosenModel(get())?.key ?? null
  const open = await attempt(call<OpenChat>('ready', { title: t.kinds[kind][0], text: t.ask[kind], said: t.said(kind, pageOf(kind)), model, effort: chosenEffort(get()) }))
  if (!open) return false
  const made = findItems(open.messages, null).items[0]
  if (made) showBeside(open.chat.id, made.versions.at(-1)!.ref)
  answered(open)
  void refreshChats()
  return true
}

/** Which side stays when there is less room than the picture needs: the one with the hero. */
const STAYS: Record<Starter, string> = { jump: 'xMinYMax slice', above: 'xMinYMin slice', puzzle: 'xMidYMid slice' }

/** The beginning of its first level, with the hero some steps further on. */
export function Picture({ kind, steps = 0 }: { kind: Starter; steps?: number }) {
  const { back, squares, wide, high } = useMemo(() => pictureOf(kind), [kind])
  const ground = meant(back) ? sprite.url(back) : null
  const id = useId()
  return (
    <svg viewBox={`0 0 ${wide} ${high}`} preserveAspectRatio={STAYS[kind]} aria-hidden style={{ background: ground ? undefined : back }}>
      {ground && <>
        <pattern id={id} width={1} height={1} patternUnits="userSpaceOnUse"><image href={ground} width={1.02} height={1.02} /></pattern>
        <rect width={wide} height={high} fill={`url(#${id})`} />
      </>}
      {squares.map(({ x, y, name, look }) => {
        const at = name === 'hero' ? x + steps : x
        if (meant(look)) return <image key={`${x} ${y}`} href={sprite.url(look)} x={at} y={y} width={1.02} height={1.02} />
        return <circle key={`${x} ${y}`} cx={at + 0.5} cy={y + 0.5} r={0.32} fill={look} />
      })}
    </svg>
  )
}

/** The games to begin with. */
export function NewGame({ onClose }: { onClose: () => void }) {
  const [busy, setBusy] = useState(false)
  const pick = async (kind: Starter) => {
    setBusy(true)
    if (await begin(kind)) onClose()
    else setBusy(false)
  }
  return (
    <Dialog title={t.make} onClose={onClose} className="new-game">
      <header><h2>{t.make}</h2><IconButton icon="close" label={text.close} onClick={onClose} /></header>
      <p className="muted">{t.about}</p>
      <div className="starters">
        {STARTERS.map((kind) => (
          <button key={kind} type="button" disabled={busy} onClick={() => void pick(kind)}>
            <Picture kind={kind} />
            <span><b>{t.kinds[kind][0]}</b><small className="muted">{t.kinds[kind][1]}</small></span>
          </button>
        ))}
      </div>
      <p className="muted">{t.other}</p>
    </Dialog>
  )
}
