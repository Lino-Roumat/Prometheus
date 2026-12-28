// The sprite maker: a ready picture for somebody in the game, changed by hand, and put into its code. No model has to
// be there for that. Only a game that doesn't draw sprites yet needs one, to bring them in.

import { useMemo, useState } from 'react'
import { COLOURS, FIXED, letters, colourOf } from '../../libraries/sprites/colours'
import { GROUPS, signOf, type Sprite } from '../../libraries/sprites/set'
import { chosenModel } from '../chosen'
import { isFile } from '../files/item'
import { useAsked } from '../panel/home'
import type { Item } from '../panel/items'
import { withParts } from '../panel/pointed'
import { usePanel } from '../panel/state'
import { useApp } from '../store'
import { text } from '../text'
import { Icon } from '../ui/Icon'
import { Button, Dialog, IconButton, Pick } from '../ui/parts'
import { keepIn } from './keep'
import { drawingOf, hasKit, madeIn, usesIn, withPicture, type Use } from './pictures'
import { drawn, EMPTY, filled, isEven, nameFrom, NOTHING, readyOf, type Drawing } from './pixels'
import { Face, Pixels, Walking } from './Canvas'
import './sprites.css'

const t = text.sprites
const READY: Drawing[] = Object.values(GROUPS).flat()
type Tool = keyof typeof t.tools
const TONES = ['1', '2', '3', '4']

const nameOf = (use: Use) => t.pieces[use.name] ?? use.name
/** What it looks like, or what it could look like when it is a colour, a shape or a sign so far. */
const drawingFor = (use: Use, made: Map<string, Sprite>) => drawingOf(use.look, made) ?? drawingOf(signOf(use.look) ?? (use.name === 'back' ? 'floor' : use.name), made)

export function SpriteMaker({ item, code, title, onClose }: { item: Item; code: string; title: string; onClose: () => void }) {
  const { made, uses } = useMemo(() => {
    const made = madeIn(code)
    return { made, uses: usesIn(code).map((use) => ({ use, drawing: drawingOf(use.look, made) })) }
  }, [code])
  const first = uses.find((u) => /hero|player/i.test(u.use.name)) ?? uses.find((u) => u.drawing) ?? uses[0]
  const [use, setUse] = useState<Use | undefined>(first?.use)
  const [now, setNow] = useState<Drawing>((first && drawingFor(first.use, made)) ?? READY[0]!)
  const [before, setBefore] = useState<Drawing[]>([])
  const [tool, setTool] = useState<Tool>('pen')
  const [both, setBoth] = useState(isEven(now.rows))
  const [letter, setLetter] = useState('2')
  const [who, setWho] = useState('')
  const [busy, setBusy] = useState(false)
  const { ask } = usePanel()
  const asked = useAsked(item)
  const model = useApp(chosenModel)
  const writing = useApp((s) => !!s.open && s.busy.includes(s.open.chat.id))
  const colours = { ...letters(colourOf(now.colour)!), ...now.own }

  const take = (drawing: Drawing, for_: Use | undefined) => {
    setUse(for_)
    setNow(drawing)
    setBefore([])
    setBoth(isEven(drawing.rows))
  }
  /** A quick finger moves more than once before the screen follows, so each change builds on the one before. */
  const change = (to: (d: Drawing) => Partial<Drawing>, remember = true) => {
    if (remember) setBefore((all) => [...all.slice(-99), now])
    setNow((d) => ({ ...d, ...to(d) }))
  }
  const onDraw = (from: [number, number], to: [number, number], isFirst: boolean) => {
    const with_ = tool === 'rub' ? NOTHING : letter
    if (tool !== 'fill') return change((d) => ({ rows: drawn(d.rows, from, to, with_, both) }), isFirst)
    if (isFirst) change((d) => ({ rows: filled(d.rows, to, with_, both) }))
  }

  const sprite: Drawing = { ...now, name: nameFrom(now.name) || t.own }
  const after = withPicture(code, sprite, use)
  const same = after === code
  const byHand = !readyOf(sprite)
  const empty = now.rows.every((r) => !r.replaceAll(NOTHING, ''))
  // somebody whose place in the code isn't clear is for a model
  const asks = !use
  const keep = async () => {
    if (!after) return
    setBusy(true)
    const done = same || (await keepIn({ item, before: code, after, asked: t.keepAsk(title, sprite.name, use ? nameOf(use) : null), said: t.keepSaid }))
    if (done) onClose()
    else setBusy(false)
  }
  const askFor = async () => {
    if (!model) return
    setBusy(true)
    const look = byHand || sprite.colour === readyOf(sprite)?.colour ? sprite.name : `${sprite.name} ${sprite.colour}`
    const there = !byHand || (!!after && (await keepIn({ item, before: code, after, asked: t.keepAsk(title, sprite.name, null), said: t.keepSaid })))
    if (there && (await ask(withParts(t.askWords(look, who.trim() || t.whoHint, byHand), [], asked, isFile(item)), model))) onClose()
    else setBusy(false)
  }

  const tile = (drawing: Drawing, label: string, on: boolean, click: () => void) => (
    <button key={label} type="button" className="sprite-tile" title={label} aria-label={label} aria-pressed={on} onClick={click}><Face drawing={drawing} /></button>
  )
  const swatch = (l: string, label: string, colour: string) => (
    <button key={l} type="button" className="swatch" title={label} aria-label={label} aria-pressed={tool !== 'rub' && letter === l} style={{ background: colour }} onClick={() => { setLetter(l); if (tool === 'rub') setTool('pen') }} />
  )
  return (
    <Dialog title={t.title} onClose={onClose} className="sprite-maker">
      <header><div><h2>{t.title}</h2><p className="muted">{uses.length ? t.about : t.none}</p></div><IconButton icon="close" label={text.close} onClick={onClose} /></header>
      <div className="sprite-parts">
        <div className="sprite-lists">
          {uses.length > 0 && <section aria-label={t.inGame}>
            <h3>{t.inGame}</h3>
            <div className="sprite-uses">
              {uses.map(({ use: u, drawing }) => (
                <button key={`${u.at} ${u.name}`} type="button" aria-pressed={u === use} onClick={() => take(drawingFor(u, made) ?? now, u)}>
                  {drawing ? <Face drawing={drawing} /> : <span className="sprite other" aria-hidden style={{ background: CSS.supports('color', u.look) ? u.look : undefined }}>{CSS.supports('color', u.look) ? '' : u.look}</span>}
                  <span>{nameOf(u)}</span>
                </button>
              ))}
              {!hasKit(code) && <button type="button" aria-pressed={!use} onClick={() => take(now, undefined)}><Icon name="plus" size={24} /><span>{t.else}</span></button>}
            </div>
          </section>}
          <section aria-label={t.ready}>
            <h3>{t.ready}</h3>
            <div className="sprite-tiles">
              {[...made.values()].map((d) => tile(d, d.name, now.name === d.name, () => take(d, use)))}
              {READY.filter((d) => !made.has(d.name)).map((d) => tile(d, d.name, now.name === d.name, () => take(d, use)))}
            </div>
            <Button onClick={() => take({ name: t.own, colour: 'red', rows: EMPTY }, use)}>{t.empty}</Button>
          </section>
        </div>
        <section className="sprite-draws">
          <div className="sprite-now"><span className="sprite-walk"><Walking drawing={now} /></span><label className="field">{use ? t.nameFor(nameOf(use)) : t.name}<input value={now.name} maxLength={24} spellCheck={false} onChange={(e) => { const name = e.target.value; change(() => ({ name }), false) }} /></label></div>
          <Pixels drawing={now} onDraw={onDraw} />
          <div className="sprite-tools">
            <Pick label={t.tool} value={tool} options={Object.entries(t.tools) as [Tool, string][]} onPick={setTool} />
            <label className="check"><input type="checkbox" checked={both} onChange={(e) => setBoth(e.target.checked)} />{t.both}</label>
            <IconButton icon="redo" label={t.undo} disabled={!before.length} onClick={() => { setNow({ ...before.at(-1)!, name: now.name }); setBefore(before.slice(0, -1)) }} />
          </div>
          <div className="swatches" role="group" aria-label={t.colours}>
            {TONES.map((l, n) => swatch(l, t.tones[n]!, colours[l]!))}
            {[...Object.keys(FIXED), ...Object.keys(now.own ?? {})].map((l) => swatch(l, t.colour(colours[l]!), colours[l]!))}
          </div>
          <div className="swatches main" role="group" aria-label={t.main}>
            <span className="muted">{t.main}</span>
            {Object.entries(COLOURS).map(([name, hex]) => <button key={name} type="button" className="swatch" title={name} aria-label={name} aria-pressed={now.colour === name} style={{ background: hex }} onClick={() => change(() => ({ colour: name }))} />)}
            <input type="color" className="swatch" title={t.other} aria-label={t.other} value={colourOf(now.colour)!} onChange={(e) => { const colour = e.target.value; change(() => ({ colour }), false) }} />
          </div>
        </section>
      </div>
      <div className="actions">
        {after === null && !asks && <span className="muted">{t.noPlace}</span>}
        {asks && <label className="field who">{t.who}<input value={who} placeholder={t.whoHint} onChange={(e) => setWho(e.target.value)} /></label>}
        <Button onClick={onClose}>{text.cancel}</Button>
        {asks
          ? <Button kind="main" disabled={busy || writing || !model || empty} onClick={() => void askFor()}>{t.ask}</Button>
          : <Button kind="main" disabled={busy || writing || !after || same || empty} onClick={() => void keep()}>{t.keep}</Button>}
      </div>
    </Dialog>
  )
}
