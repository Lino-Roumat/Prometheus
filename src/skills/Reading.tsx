import { useState, type ReactNode } from 'react'
import { Markdown } from '../chat/Markdown'
import { chosenModel } from '../chosen'
import { useApp } from '../store'
import { text } from '../text'
import { Icon } from '../ui/Icon'
import { Pick } from '../ui/parts'
import { tooLongFor } from './state'
import type { Alarm, Inside, Needs, Note, SkillFile } from './types'

const t = text.skills

/** Where it works, and what to know before. */
export function Labels({ needs, notes, tokens, shortTokens, alone }: { needs: Needs; notes: Note[]; tokens: number; shortTokens?: number | null; alone?: boolean }) {
  const model = useApp(chosenModel)
  const long = tooLongFor({ tokens, shortTokens }, model)
  return (
    <ul className="skill-labels">
      <li><Icon name={needs === 'nothing' ? 'check' : needs === 'folder' ? 'folder' : 'terminal'} size={16} />{t.needs[needs]}</li>
      {alone !== undefined && <li><Icon name="cap" size={16} />{alone ? t.shelf.byItself : t.shelf.byCommand}</li>}
      {long && <li><Icon name="close" size={16} />{t.tooLong(model!.name)}</li>}
      {notes.map((n) => <li key={n}><Icon name="question" size={16} />{t.notes[n]}</li>)}
    </ul>
  )
}

/** Lines that people who mean harm write. */
export function Alarms({ all }: { all: Alarm[] }) {
  if (!all.length) return null
  return (
    <section className="problem skill-alarms" role="alert">
      <b>{t.alarmsTitle}</b>
      <p>{t.alarmsAbout}</p>
      <ul>
        {all.map((a, n) => <li key={n}>{t.alarms[a.what]}{a.file !== 'SKILL.md' && <small> · {a.file}</small>}{a.line && <code>{a.line}</code>}</li>)}
      </ul>
    </section>
  )
}

function File({ f }: { f: SkillFile }) {
  const [open, setOpen] = useState(false)
  return (
    <li>
      <button type="button" aria-expanded={open} onClick={() => setOpen(!open)}>
        <Icon name={f.program ? 'code' : 'file'} size={16} />
        <span>{f.name}</span>
        <small>{f.program ? `${t.one.program}, ${t.one.file(f.size)}` : t.one.file(f.size)}</small>
        <Icon name={open ? 'down' : 'right'} size={16} />
      </button>
      {open && (f.text === null ? <p className="muted">{t.one.sealed}</p> : <pre className="output">{f.text}</pre>)}
    </li>
  )
}

/** All that is in a skill, as it is. */
export function Contents({ inside, children }: { inside: Inside; children?: ReactNode }) {
  const [which, setWhich] = useState<'whole' | 'short'>('whole')
  const short = inside.short && which === 'short'
  return (
    <>
      <section className="skill-words" aria-label={t.one.words}>
        <header>
          <h3>{t.one.words}</h3>
          {inside.short && <Pick label={t.one.words} value={which} options={[['whole', t.one.whole], ['short', t.one.short]]} onPick={setWhich} />}
        </header>
        {short && <p className="muted">{t.one.shortAbout}</p>}
        <div className="skill-text"><Markdown text={short ? inside.short! : inside.words} /></div>
      </section>
      {inside.files.length > 0 && (
        <section className="skill-files" aria-label={t.one.files}>
          <h3>{t.one.files}</h3>
          <ul>{inside.files.map((f) => <File key={f.name} f={f} />)}</ul>
        </section>
      )}
      {inside.files.some((f) => f.program) && <p className="muted">{t.one.rights}</p>}
      {children}
    </>
  )
}
