import { useApp } from '../store'
import { text } from '../text'
import type { Message } from '../types'
import { Icon } from '../ui/Icon'
import { delivery, reports } from './report'
import './github.css'

const t = text.github.work

type Part = ReturnType<typeof reports>[number]

function Counts({ facts: f }: { facts: Part['facts'] }) {
  const known = f.changeState === 'done' || f.changeState === 'undone' || !f.paths.length
  const undone = f.changeState === 'undone'
  const counts = known ? t.counts(f.reads.length, f.paths.length, undone) : t.recordedCounts(f.reads.length, f.paths.length)
  if (!f.reads.length && !f.paths.length && !f.commands.length) return <p>{counts}</p>
  return <details>
    <summary>{counts}</summary>
    {f.reads.length > 0 && <p><b>{t.read}</b> {f.reads.join(', ')}</p>}
    {f.sections.map(line => <p key={line}>{line}</p>)}
    {f.paths.length > 0 && <p><b>{known ? (undone ? t.restored : t.changed) : t.recorded}</b> {f.paths.join(', ')}</p>}
    {f.commands.map((line, i) => <p key={i}><code>{line}</code></p>)}
  </details>
}

function PartWork({ part: { m, part, facts: f }, grouped, many }: { part: Part; grouped: boolean; many: boolean }) {
  const label = [t.part(part), m.modelName || m.model, m.place && text.place[m.place]].filter(Boolean).join(' · ')
  return <div className="repo-part" data-work-record={m.id}>
    {grouped && <div className="repo-part-title"><b>{label}</b>{many && <small>{t.calls(f.calls)}</small>}</div>}
    <Counts facts={f} />
    {!many && <p>{f.commands.length ? t.ran(f.commands.length) : t.none}</p>}
    {f.checks.map(([target, result], i) => <p key={i}><b>{target}</b> {result}</p>)}
    {f.failed > 0 && <p className="repo-warning">{t.failed(f.failed)}</p>}
    {f.refused > 0 && <p className="repo-warning">{t.refused(f.refused)}</p>}
    {f.changeState === 'undoing' && <p>{text.agent.changes.halfUndone}</p>}
    {f.changeState === 'bringingBack' && <p>{text.agent.changes.halfBack}</p>}
    {f.sends.map(s => <p key={s.id}>{delivery(s)}</p>)}
    {!f.sends.length && f.paths.length > 0 && f.changeState !== 'undone' && <p>{grouped ? t.localPart : t.local}</p>}
  </div>
}

/** One summary of the actual completed repository work in a visible answer.
 * Nothing is inferred from prose; the receipts and actions stay on their records. */
export function Work({ records, live }: { records: readonly Message[]; live: boolean }) {
  const linked = useApp(s => !!s.projects.find(p => p.id === s.open?.chat.projectId)?.repo)
  const parts = reports(records, linked, live)
  if (!parts.length) return null
  const calls = parts.reduce((n, p) => n + p.facts.calls, 0)
  const commands = parts.reduce((n, p) => n + p.facts.commands.length, 0)
  return (
    <section className="repo-work" aria-label={t.title}>
      <header><Icon name="repo" size={16} /><b>{t.title}</b><small>{t.calls(calls)}</small></header>
      {live && <p className="muted">{t.soFar}</p>}
      {parts.length > 1 && <p>{commands ? t.ran(commands) : t.none}</p>}
      {parts.map(part => <PartWork key={part.m.id} part={part} grouped={records.length > 1} many={parts.length > 1} />)}
    </section>
  )
}
