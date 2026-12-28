// The sound maker: a ready sound for something that happens in the game, changed by ear, and put into its code. The
// sister of SpriteMaker.tsx. No model has to be there, except for something we don't find in the code.

import { useEffect, useMemo, useState } from 'react'
import { tuneOf, waveOf, meant, isSilent } from '../../libraries/sounds'
import { played } from '../../libraries/sounds/notes'
import { goRound, play } from '../../libraries/sounds/player'
import { SOUNDS, type Sound } from '../../libraries/sounds/set'
import { TUNES } from '../../libraries/sounds/tunes'
import { chosenModel } from '../chosen'
import { isFile } from '../files/item'
import { useAsked } from '../panel/home'
import type { Item } from '../panel/items'
import { withParts } from '../panel/pointed'
import { usePanel } from '../panel/state'
import { useApp } from '../store'
import { text } from '../text'
import { Icon } from '../ui/Icon'
import { Button, Dialog, IconButton } from '../ui/parts'
import { heardIn, madeSounds, withSound, type Heard } from './heard'
import { keepIn } from './keep'
import { nameFrom } from './pixels'
import { another, outline, shaped } from './shape'
import './sprites.css'
import './sounds.css'

const t = text.sounds
/** How far a slider goes to each side, and what its end does. */
const ENDS = { higher: 3, longer: 3, louder: 3 }
type Slider = keyof typeof ENDS
const MIDDLE: Record<Slider, number> = { higher: 0, longer: 0, louder: 0 }
/** What has no sound yet begins with one that fits. */
const FIRST = { up: 'coin', down: 'hit', jump: 'jump' } as Record<string, string>

const wordsFor = ({ at, name }: Heard) => (at === 'music' ? t.music : at === 'up' ? t.up(name) : at === 'down' ? t.down(name) : at === 'jump' ? t.jump(name) : at === 'played' ? name : (t.kit[name] ?? name))

function Wave({ sound }: { sound: Sound }) {
  const parts = useMemo(() => outline(waveOf(sound), 90), [sound])
  return (
    <svg className="sound-wave" viewBox="0 0 270 80" role="img" aria-label={t.wave}>
      {parts.map((p, i) => <rect key={i} x={i * 3} y={40 - Math.max(0.6, p * 38)} width="2" height={Math.max(1.2, p * 76)} rx="1" />)}
    </svg>
  )
}

export function SoundMaker({ item, code, title, onClose }: { item: Item; code: string; title: string; onClose: () => void }) {
  const { all, made } = useMemo(() => ({ all: heardIn(code), made: madeSounds(code) }), [code])
  /** Which sound a name means in this game. */
  const soundOf = (name: string): { name: string; sound: Sound } | null => {
    const own = made.get(name.toLowerCase())
    const ready = own ?? meant(name)?.sound
    if (!ready) return null
    const known = own ? name.toLowerCase() : ([...SOUNDS].find(([, s]) => s === ready)?.[0] ?? name)
    const way = own ? undefined : meant(name)!.way
    return { name: known, sound: way && Object.values(way).some((n) => n !== 1) ? shaped(ready, way) : ready }
  }
  const forUse = (u: Heard | undefined) => soundOf(u?.sound && !isSilent(u.sound) ? u.sound : ((u && FIRST[u.at]) ?? 'coin'))!
  const [use, setUse] = useState<Heard | undefined>(all.find((u) => u.at !== 'music'))
  const [{ name, sound }, setNow] = useState(() => forUse(use))
  const [silent, setSilent] = useState(false)
  /** It was changed here, so it is no longer the one with this name. */
  const [own, setOwn] = useState<string | null>(null)
  const [sliders, setSliders] = useState(MIDDLE)
  const [tune, setTune] = useState(() => all.find((u) => u.at === 'music')!.sound)
  const [heard, setHeard] = useState('')
  const [when, setWhen] = useState('')
  const [busy, setBusy] = useState(false)
  const { ask } = usePanel()
  const asked = useAsked(item)
  const model = useApp(chosenModel)
  const writing = useApp((s) => !!s.open && s.busy.includes(s.open.chat.id))

  const listen = (name: string) => {
    setHeard(name)
    const what = tuneOf(name)
    goRound(name, name && what ? () => played(what, true) : null)
  }
  useEffect(() => () => goRound('', null), [])

  const isMusic = use?.at === 'music'
  const now = useMemo(() => (Object.values(sliders).every((v) => !v) ? sound : shaped(sound, { higher: ENDS.higher ** (sliders.higher / 100), longer: ENDS.longer ** (sliders.longer / 100), louder: ENDS.louder ** (sliders.louder / 100) })), [sound, sliders])
  const hear = (what: Sound) => play(String(Math.random()), () => waveOf(what))
  const take = (next: { name: string; sound: Sound }, for_: Heard | undefined, aloud = true) => {
    if (heard) listen('')
    setUse(for_)
    setNow(next)
    setOwn(null)
    setSilent(false)
    setSliders(MIDDLE)
    if (aloud) hear(next.sound)
  }
  const choose = (u: Heard | undefined) => {
    if (u?.at === 'music') return setUse(u)
    take(forUse(u), u, !!u?.sound && !isSilent(u.sound))
    setSilent(!!u && (!u.sound || isSilent(u.sound)))
  }
  const changes = (to: () => void) => {
    to()
    setSilent(false)
    setOwn((o) => o ?? (made.has(name) ? name : t.own(name)))
  }

  const called = own === null ? name : nameFrom(own) || t.own(name)
  const mine = own !== null
  const after = use ? withSound(code, isMusic ? tune : silent ? '' : called, use, mine && !isMusic && !silent ? now : undefined) : null
  const same = after === code || (!mine && !isMusic && !silent && !!use && name === forUse(use).name && !!use.sound && !isSilent(use.sound))
  const keep = async () => {
    if (!after || !use) return
    setBusy(true)
    const asks = isMusic ? t.musicAsk(title, tune) : t.keepAsk(title, silent ? '' : called, wordsFor(use))
    if (await keepIn({ item, before: code, after, asked: asks, said: t.keepSaid })) onClose()
    else setBusy(false)
  }
  const askFor = async () => {
    if (!model) return
    setBusy(true)
    const words = withParts(t.askWords(called, when.trim() || t.whenHint, mine), [], asked, isFile(item))
    const with_ = mine ? withSound(code, called, { name: called, sound: called, at: 'played' }, now) : code
    const there = !mine || (!!with_ && (await keepIn({ item, before: code, after: with_, asked: t.keepAsk(title, called, when.trim() || t.whenHint), said: t.keepSaid })))
    if (there && (await ask(words, model))) onClose()
    else setBusy(false)
  }

  const chip = (label: string, on: boolean, click: () => void, icon?: 'play' | 'close') => (
    <button key={label} type="button" aria-pressed={on} onClick={click}>{icon && <Icon name={icon} size={14} />}{label}</button>
  )
  return (
    <Dialog title={t.title} onClose={onClose} className="sprite-maker sound-maker">
      <header><div><h2>{t.title}</h2><p className="muted">{all.length > 1 ? t.about : t.none}</p></div><IconButton icon="close" label={text.close} onClick={onClose} /></header>
      <div className="sprite-parts">
        <div className="sprite-lists">
          <section aria-label={t.inGame}>
            <h3>{t.inGame}</h3>
            <div className="sound-uses">
              {all.map((u) => (
                <button key={`${u.at} ${u.name}`} type="button" aria-pressed={u === use} onClick={() => choose(u)}>
                  <span>{wordsFor(u)}</span><small>{u.sound && !isSilent(u.sound) ? u.sound : t.silent}</small>
                </button>
              ))}
              <button type="button" aria-pressed={!use} onClick={() => choose(undefined)}><span>{t.else}</span><small>…</small></button>
            </div>
          </section>
          <section aria-label={isMusic ? t.music : t.ready}>
            <h3>{isMusic ? t.music : t.ready}</h3>
            <div className="sound-chips">
              {use && chip(t.silent, isMusic ? !tune : silent, () => { listen(''); if (isMusic) setTune(''); else { setSilent(true); setOwn(null) } })}
              {isMusic
                ? [...TUNES.keys()].map((name) => chip(name, tune === name, () => { setTune(name); listen(name) }))
                : <>
                  {[...made].map(([name, sound]) => chip(name, !silent && called === name, () => take({ name, sound }, use)))}
                  {[...SOUNDS].filter(([n]) => !made.has(n)).map(([n, s]) => chip(n, !silent && called === n, () => take({ name: n, sound: s }, use)))}
                </>}
            </div>
          </section>
        </div>
        <section className="sprite-draws">
          {isMusic
            ? <Button disabled={!tune} onClick={() => listen(heard ? '' : tune)}><Icon name={heard ? 'stop' : 'play'} />{heard ? t.stop : t.play}</Button>
            : <>
              {mine && <label className="field">{use ? t.nameFor(wordsFor(use)) : t.name}<input value={own} maxLength={24} spellCheck={false} onChange={(e) => setOwn(e.target.value)} /></label>}
              <button type="button" className="sound-play" aria-label={t.play} disabled={silent} onClick={() => hear(now)}><Wave sound={now} /><Icon name="play" size={26} /></button>
              {(Object.keys(ENDS) as Slider[]).map((s) => (
                <label key={s} className="sound-slider"><span>{t[s]}</span><input type="range" min={-100} max={100} step={5} value={sliders[s]} onChange={(e) => { const v = Number(e.target.value); changes(() => setSliders((all) => ({ ...all, [s]: v }))) }} onPointerUp={() => hear(now)} onKeyUp={() => hear(now)} /></label>
              ))}
              <div className="sound-more">
                <Button onClick={() => { const next = another(now); changes(() => { setNow({ name, sound: next }); setSliders(MIDDLE) }); hear(next) }}>{t.another}</Button>
                {mine && <Button onClick={() => take(soundOf(name)!, use)}>{t.back}</Button>}
              </div>
            </>}
        </section>
      </div>
      <div className="actions">
        {use && after === null && <span className="muted">{t.noPlace}</span>}
        {!use && <label className="field who">{t.when}<input value={when} placeholder={t.whenHint} onChange={(e) => setWhen(e.target.value)} /></label>}
        <Button onClick={onClose}>{text.cancel}</Button>
        {use
          ? <Button kind="main" disabled={busy || writing || !after || same} onClick={() => void keep()}>{t.keep}</Button>
          : <Button kind="main" disabled={busy || writing || !model} onClick={() => void askFor()}>{t.ask}</Button>}
      </div>
    </Dialog>
  )
}
