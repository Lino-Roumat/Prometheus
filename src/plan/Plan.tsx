// The list of what must work in a game or app, at its place in the activity timeline. While it is built the person sees what is planned,
// and at the end what really works.

import { useState } from 'react'
import { text } from '../text'
import { Icon } from '../ui/Icon'
import { List } from './List'
import { count, type Point } from './points'
import './plan.css'

const t = text.plan

export function Plan({ points, live, latest }: { points: Point[]; live: boolean; latest: boolean }) {
  const [choice, setOpen] = useState<boolean>()
  const [works, tried] = [count(points, 'works'), points.some((p) => p.is)]
  // What is all right and older finished plans need no room.
  const open = choice ?? (live || (latest && works < points.length))
  return (
    <section className="plan-step" aria-label={t.title}>
      <button type="button" className="step" aria-expanded={open} onClick={() => setOpen(!open)}>
        <Icon name="list" /><span>{t.title} · {tried ? t.works(works, points.length) : t.points(points.length)}</span>
        <Icon name={open ? 'down' : 'right'} size={16} />
      </button>
      {open && <div className="step-more plan-card"><List points={points} /></div>}
    </section>
  )
}
