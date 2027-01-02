// The steps of a big job, as the model wrote them down and ticks them off. See core/src/agent/to_do.rs.

import { useState } from 'react'
import { value } from '../steps/field'
import { text } from '../text'
import type { Message, Step } from '../types'
import { Icon } from '../ui/Icon'
import './todo.css'

const t = text.agent.toDo
export const TO_DO = 'to_do'

export interface Part {
  name: string
  done: boolean
}

export function partsOf(s: Step): Part[] {
  const parts = value(s, 'parts')
  return Array.isArray(parts) ? parts.filter((p): p is Part => typeof p?.name === 'string') : []
}

export const buildPlan = (s: Step) => s.tool === TO_DO && value(s, 'buildPlan') === true

/** Only ticks something off, which the list itself shows already. */
export const onlyTicks = (s: Step) => s.tool === TO_DO && s.state === 'done' && value(s, 'began') !== true

/** The list among the steps, as it stands by now. */
export function asItIsNow(steps: Step[]): Step[] {
  const lists = steps.filter((s) => s.tool === TO_DO && s.state === 'done')
  const [began, last] = [lists.findLast((s) => !onlyTicks(s)), lists.at(-1)]
  if (!began || !last || began === last || buildPlan(began) !== buildPlan(last)) return steps
  // Older saved builds combined fixed milestones and model actions.
  const parts = partsOf(last)
  if (buildPlan(began) && value(began, 'modelPlan') !== true) {
    const [scope, , ...verification] = partsOf(began)
    if (!scope) return steps
    parts.unshift(scope)
    parts.push(...verification)
  }
  return steps.map(s => s === began ? { ...s, shown: { ...Object(s.shown), parts } } : s)
}

/** `moves` is off while nothing happens, because it waits for the person or for its turn. */
export function List({ parts, live = false, moves = false }: { parts: Part[]; live?: boolean; moves?: boolean }) {
  const next = live ? parts.findIndex((p) => !p.done) : -1
  return (
    <ol className="to-do">
      {parts.map((p, n) => (
        <li key={n} data-done={p.done} aria-current={n === next ? 'step' : undefined} data-moves={n === next && moves}>
          {p.done ? <Icon name="check" /> : <i />}
          <span>{p.name}{p.done && <span className="unseen"> ({t.isDone})</span>}</span>
        </li>
      ))}
    </ol>
  )
}

/** Build progress has one home in the timeline, beside the independent verification results. */
export function BuildPlan({ parts, live, place }: { parts: Part[]; live: boolean; place?: Message['place'] }) {
  const [choice, setOpen] = useState<boolean>()
  const open = choice ?? live
  const done = parts.filter(p => p.done).length
  return <section className="plan-step" data-place={place ?? undefined} aria-label={t.plan}>
    <button type="button" className="step" aria-expanded={open} onClick={() => setOpen(!open)}>
      <Icon name="list" /><span>{t.plan} · {t.count(done, parts.length)}</span>
      <Icon name={open ? 'down' : 'right'} size={16} />
    </button>
    {open && <div className="step-more plan-card"><List parts={parts} live={live} /></div>}
  </section>
}

/** Where a big job stands. Once all of it is done, the list is only among the steps. */
export function ToDo({ m, live, moves }: { m: Message; live: boolean; moves: boolean }) {
  const last = m.steps.findLast((s) => s.tool === TO_DO && s.state === 'done')
  if (last && buildPlan(last)) return null
  const parts = last ? partsOf(last) : []
  const done = parts.filter((p) => p.done).length
  if (!parts.length || (!live && done === parts.length)) return null
  return (
    <section className="to-do-card" data-place={m.place ?? undefined} aria-label={t.title}>
      <header><h2>{t.title}</h2><span className="muted">{t.count(done, parts.length)}</span></header>
      <List parts={parts} live={live} moves={moves} />
    </section>
  )
}
