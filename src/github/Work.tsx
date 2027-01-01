import type { MouseEventHandler, ReactNode } from 'react'
import { useAnswerActions } from '../chat/AnswerActions'
import { useApp } from '../store'
import { text } from '../text'
import type { Message } from '../types'
import { Icon } from '../ui/Icon'
import { Row } from '../steps/Steps'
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

/** The timeline already has the individual tools and What changed has the
 * file actions. Keep just the useful recap, without zero counts or nested cards. */
function CompactCounts({ facts: f }: { facts: Part['facts'] }) {
  const restored = f.changeState === 'undone' && f.paths.length > 0
  const hasOther = restored || f.checks.length || f.sends.length || f.failed || f.refused || f.changeState === 'undoing' || f.changeState === 'bringingBack'
  return <>
    {f.reads.length > 0 && <p><b>{t.read}</b> {f.reads.join(', ')}</p>}
    {f.sections.map(line => <p key={line}>{line}</p>)}
    {f.commands.map((line, i) => <p key={i}><code>{line}</code></p>)}
    {restored && <p><b>{t.restored}</b> {f.paths.join(', ')}</p>}
    {!f.calls && f.paths.length > 0 && !restored && <p>{t.pathsOnly(f.paths.length)}</p>}
    {!!f.calls && !f.reads.length && !f.commands.length && !hasOther && <p>{t.seeSteps}</p>}
  </>
}

type PartProps = { part: Part; grouped: boolean; many: boolean; timeline: boolean; current?: Message }
function PartWork({ part: { m, part, facts: f }, grouped, many, timeline, current, menu, onContextMenu }: PartProps & { menu?: ReactNode; onContextMenu?: MouseEventHandler<HTMLDivElement> }) {
  const differs = !current || m.model !== current.model || m.modelName !== current.modelName || m.place !== current.place
  const label = [t.part(part), (!timeline || differs) && (m.modelName || m.model), (!timeline || differs) && m.place && text.place[m.place]].filter(Boolean).join(' · ')
  return <div className="repo-part" data-work-record={m.id} onContextMenu={onContextMenu}>
    {menu}
    {grouped && <div className="repo-part-title"><b>{label}</b>{many && !timeline && <small>{t.calls(f.calls)}</small>}</div>}
    {timeline ? <CompactCounts facts={f} /> : <Counts facts={f} />}
    {!timeline && !many && <p>{f.commands.length ? t.ran(f.commands.length) : t.none}</p>}
    {f.checks.map(([target, result], i) => <p key={i}><b>{target}</b> {result}</p>)}
    {f.failed > 0 && <p className="repo-warning">{t.failed(f.failed)}</p>}
    {f.refused > 0 && <p className="repo-warning">{t.refused(f.refused)}</p>}
    {f.changeState === 'undoing' && <p>{text.agent.changes.halfUndone}</p>}
    {f.changeState === 'bringingBack' && <p>{text.agent.changes.halfBack}</p>}
    {f.sends.map(s => <p key={s.id}>{delivery(s)}</p>)}
    {!timeline && !f.sends.length && f.paths.length > 0 && f.changeState !== 'undone' && <p>{grouped ? t.localPart : t.local}</p>}
  </div>
}

/** Older work used to be inside its record. Its menu must still act on that
 * record, not bubble to the newest answer that contains this shared summary. */
function EarlierPartWork({ busy, ...props }: PartProps & { busy: boolean }) {
  const actions = useAnswerActions(props.part.m, busy)
  return <PartWork {...props} onContextMenu={e => { e.stopPropagation(); actions.contextMenu(e) }}
    menu={<>{actions.items(false, undefined, text.chat.earlierActions)}{actions.going.dialog}</>} />
}

/** One summary of the actual completed repository work in a visible answer.
 * Nothing is inferred from prose; the receipts and actions stay on their records. */
type Props = { records: readonly Message[]; live: boolean; busy: boolean }

export const useLinkedRepository = () => useApp(s => !!s.projects.find(p => p.id === s.open?.chat.projectId)?.repo)

function WorkSummary({ records, live, busy, timeline }: Props & { timeline: boolean }) {
  const linked = useLinkedRepository()
  const parts = reports(records, linked, live)
  if (!parts.length) return null
  const calls = parts.reduce((n, p) => n + p.facts.calls, 0)
  const commands = parts.reduce((n, p) => n + p.facts.commands.length, 0)
  const current = records.at(-1)
  const grouped = records.length > 1, many = parts.length > 1
  const content = (
    <section className={timeline ? 'repo-work in-timeline' : 'repo-work'} aria-label={t.title}>
      {!timeline && <header><Icon name="repo" size={16} /><b>{t.title}</b><small>{t.calls(calls)}</small></header>}
      {live && <p className="muted">{t.soFar}</p>}
      {!timeline && many && <p>{commands ? t.ran(commands) : t.none}</p>}
      {parts.map(part => part.m.id === current?.id
        ? <PartWork key={part.m.id} part={part} grouped={grouped} many={many} timeline={timeline} current={current} />
        : <EarlierPartWork key={part.m.id} part={part} grouped={grouped} many={many} timeline={timeline} current={current} busy={busy} />)}
    </section>
  )
  return timeline ? <Row icon="repo" words={t.timelineTitle(calls)} more={content} /> : content
}

/** The historical 1.55.4 tour keeps its original illustration. */
export const Work = (props: Props) => <WorkSummary {...props} timeline={false} />

export const RepositoryWork = (props: Props) => <WorkSummary {...props} timeline />
