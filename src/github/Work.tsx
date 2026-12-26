import { useApp } from '../store'
import { text } from '../text'
import type { Message } from '../types'
import { Icon } from '../ui/Icon'
import { delivery, report } from './report'
import './github.css'

const t = text.github.work

/** Show facts independently of what the model writes, including when it stops early. */
export function Work({ m }: { m: Message }) {
  const repo = useApp((s) => s.projects.find((p) => p.id === s.open?.chat.projectId)?.repo?.name)
  if (!repo || !m.steps.length) return null
  return <Summary m={m} />
}

export function Summary({ m }: { m: Message }) {
  const { reads, sections, checks, commands, calls, failed, paths, undone, send } = report(m)
  if (!calls) return null
  return (
    <section className="repo-work" aria-label={t.title}>
      <header><Icon name="repo" size={16} /><b>{t.title}</b><small>{t.calls(calls)}</small></header>
      <details>
        <summary>{t.counts(reads.length, paths.length, undone)}</summary>
        {reads.length > 0 && <p><b>{t.read}</b> {reads.join(', ')}</p>}
        {sections.map((line) => <p key={line}>{line}</p>)}
        {paths.length > 0 && <p><b>{undone ? t.restored : t.changed}</b> {paths.join(', ')}</p>}
        {commands.map((line, i) => <p key={i}><code>{line}</code></p>)}
      </details>
      <p>{commands.length ? t.ran(commands.length) : t.none}</p>
      {checks.map(([target, result]) => <p key={target}><b>{target}</b> {result}</p>)}
      {failed > 0 && <p className="repo-warning">{t.failed(failed)}</p>}
      {send ? <p>{delivery(send)}</p> : paths.length > 0 && !undone && <p>{t.local}</p>}
    </section>
  )
}
