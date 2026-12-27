import { useState } from 'react'
import { useCalm } from '../agent/calm'
import { call } from '../host'
import { value } from '../steps/field'
import { attempt, useApp } from '../store'
import { text } from '../text'
import type { Message, Step } from '../types'
import { Icon } from '../ui/Icon'
import { Button } from '../ui/parts'
import { Fields, isWhole } from './Form'
import { openSkills, use, write, type Written } from './state'
import type { Card } from './types'

const t = text.skills.card

const cardOf = (s: Step) => value(s, 'skill') as Card | undefined
/** Whether a step shows a new skill. It has a card of its own. */
export const isCard = (s: Step) => s.tool === 'add_to_prometheus' && !!cardOf(s)

/** What became of a card. */
function Ended({ c, onAgain }: { c: Card; onAgain: () => void }) {
  const saved = useApp((s) => s.skills.find((k) => k.name === c.name))
  return (
    <section className="sent did" aria-label={t.title}>
      <div>
        <Icon name="cap" />
        <div><b>{c.end === 'saved' ? t.saved(c.name) : t.dropped}</b></div>
        {c.end === 'saved' ? saved && <Button onClick={() => openSkills({ is: 'one', id: saved.id })}>{t.open}</Button> : <Button onClick={onAgain}>{t.again}</Button>}
      </div>
    </section>
  )
}

function Open({ step, c, onEnd }: { step: Step; c: Card; onEnd: () => void }) {
  const calm = useCalm()
  const theirs = useApp((s) => s.skills.find((k) => k.id === c.replaces))
  const [w, setW] = useState<Written>({ name: c.name, when: c.when, words: c.words })
  const [sent, setSent] = useState(false)
  const same = w.name === c.name && w.when === c.when && w.words === c.words
  const then = async (work: Promise<unknown>) => {
    setSent(true)
    if (await work) onEnd()
    setSent(false)
  }
  return (
    <section className="ask-card skill-card" aria-label={t.title}>
      <h2><Icon name="cap" />{theirs ? t.replace(theirs.name) : t.title}</h2>
      <Fields value={w} onChange={setW} disabled={sent} />
      <div className="actions">
        <Button kind="main" disabled={!calm || sent || !isWhole(w)} onClick={() => void then(write(theirs?.id ?? null, w, step.id))}>{t.save}</Button>
        {/* what is tried is what the model wrote, so not after a change */}
        {same && <Button disabled={!calm || sent} onClick={() => use(c.name, step.id)}>{t.try}</Button>}
        <Button disabled={!calm || sent} onClick={() => void then(attempt(call('drop_skill_draft', { id: step.id }).then(() => true)))}>{t.drop}</Button>
      </div>
    </section>
  )
}

function OneCard({ step }: { step: Step }) {
  const c = cardOf(step)!
  const [again, setAgain] = useState(false)
  return c.end && !(again && c.end === 'dropped') ? <Ended c={c} onAgain={() => setAgain(true)} /> : <Open step={step} c={c} onEnd={() => setAgain(false)} />
}

/** New skills a model wrote. Nothing is saved before the person says so. */
export const SaveCards = ({ m }: { m: Message }) => m.steps.filter((s) => s.state === 'done' && isCard(s)).map((s) => <OneCard key={s.id} step={s} />)
