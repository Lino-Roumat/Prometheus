// The list of what must work in a game or app, at its place in the activity timeline. While it is built the person sees what is planned,
// and at the end what really works. They can change it at any time.

import { useState } from 'react'
import { call } from '../host'
import { attempt } from '../store'
import { text } from '../text'
import type { Step } from '../types'
import { Icon } from '../ui/Icon'
import { Button, IconButton } from '../ui/parts'
import { List } from './List'
import { count, pointsOf, wordsOf, type Point } from './points'
import './plan.css'

const t = text.plan

function Edit({ step, points, close }: { step: Step; points: Point[]; close: () => void }) {
  const [lines, setLines] = useState(() => points.map((p) => ({ was: p.text as string | null, words: wordsOf(p) })))
  const [saving, setSaving] = useState(false)
  const save = async () => {
    setSaving(true)
    // a point nobody touched goes back as the core knows it
    const texts = lines.map((l) => { const p = points.find((o) => o.text === l.was); return p && wordsOf(p) === l.words ? p.text : l.words.trim() }).filter(Boolean)
    if (await attempt(call<Step>('change_plan', { id: step.id, points: texts }))) close()
    else setSaving(false)
  }
  return (
    <form className="plan-edit" onSubmit={(e) => { e.preventDefault(); void save() }}>
      {lines.map((l, n) => (
        <div key={n}>
          <input type="text" aria-label={t.point(n + 1)} value={l.words} maxLength={220} autoFocus={l.was === null} onChange={(e) => setLines(lines.map((o, i) => (i === n ? { ...o, words: e.target.value } : o)))} />
          <IconButton icon="bin" label={t.remove(l.words)} onClick={() => setLines(lines.filter((_, i) => i !== n))} />
        </div>
      ))}
      <Button onClick={() => setLines([...lines, { was: null, words: '' }])}>{t.add}</Button>
      <p className="muted">{t.changeHint}</p>
      <div className="actions">
        <Button onClick={close}>{text.cancel}</Button>
        <Button kind="main" disabled={saving} onClick={() => void save()}>{text.save}</Button>
      </div>
    </form>
  )
}

export function Plan({ step, live, last }: { step: Step; live: boolean; last: boolean }) {
  const [choice, setOpen] = useState<boolean>()
  const [editing, setEditing] = useState(false)
  const points = pointsOf(step)
  const [works, tried] = [count(points, 'works'), points.some((p) => p.is)]
  // what is all right needs no room
  const open = choice ?? (live || (last && works < points.length))
  return (
    <section className="plan-step" aria-label={t.title}>
      <button type="button" className="step" aria-expanded={open} onClick={() => setOpen(!open)}>
        <Icon name="list" /><span>{t.title} · {tried ? t.works(works, points.length) : t.points(points.length)}</span>
        <Icon name={open ? 'down' : 'right'} size={16} />
      </button>
      {open && <div className="step-more">
        {editing && last ? <Edit step={step} points={points} close={() => setEditing(false)} /> : <>
          <List points={points} />
          {last && <Button onClick={() => setEditing(true)}>{t.change}</Button>}
        </>}
      </div>}
    </section>
  )
}
