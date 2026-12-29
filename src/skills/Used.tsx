import { field } from '../steps/field'
import type { Kind } from '../steps/field'
import { useApp } from '../store'
import { text } from '../text'
import type { Message, Step } from '../types'
import { Icon } from '../ui/Icon'
import './skills.css'

const t = text.skills.step
export const USE = 'use_skill'

const name = (s: Parameters<Kind['now']>[0]) => field(s, 'skill') ?? ''

/** How the step looks with which a model starts a skill, or reads more of it. */
export const skillKinds: Record<string, Kind> = {
  [USE]: {
    mood: 'read',
    icon: 'cap',
    now: (s) => t.now(name(s)),
    reads: (s) => t.now(name(s)),
    line: (s) => (s.state === 'failed' ? t.failed : field(s, 'file') ? t.file(field(s, 'file')!, name(s)) : t.used(name(s))),
  },
}

/** Has the answer written again without a skill. */
export type Without = { busy: boolean; answer: (name: string) => void } | null

/** The skill the person asked for with a command. It is no step of the answer, because its words came with the question. */
export const useAskedSkill = (m: Message) => {
  const name = useApp((s) => s.open?.messages.find((q) => q.id === m.parentId)?.skill?.name)
  return name && !m.without.includes(name) ? name : null
}

export const WithoutIt = ({ name, without }: { name: string; without: Without }) =>
  without && <button type="button" className="quiet without" aria-label={t.withoutOne(name)} disabled={without.busy} onClick={() => without.answer(name)}>{t.without}</button>

/** The step with which each skill was started, where the way to do without it stands. */
export const startsSkill = (m: Message, s: Step) =>
  s.tool === USE && s.state === 'done' && m.steps.find((o) => o.tool === USE && o.state === 'done' && name(o) === name(s)) === s ? name(s) : null

/** What the steps begin with when the person chose skills for this answer, or did without some. */
export function Chosen({ m, without }: { m: Message; without: Without }) {
  const asked = useAskedSkill(m)
  return (
    <>
      {asked && <div className="step"><Icon name="cap" /><span>{t.used(asked)}</span><WithoutIt name={asked} without={without} /></div>}
      {m.without.length > 0 && <div className="step"><Icon name="cap" /><span>{t.done(m.without)}</span></div>}
    </>
  )
}
