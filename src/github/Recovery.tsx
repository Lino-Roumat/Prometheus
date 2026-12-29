import { useState } from 'react'
import { call } from '../host'
import { attempt } from '../store'
import { text } from '../text'
import { Button } from '../ui/parts'
import { openLink } from './state'
import type { RepoState } from './types'

const t = text.github.recovery
interface Report {
  attempt: NonNullable<RepoState['pending']>
  head: string | null
  state: keyof typeof t.branch
  other: string[]
  local: RepoState
  paths: string[]
  pull?: { url: string; number: number; branch: string; state: keyof typeof t.state; contains: boolean; head: string | null }
}

export function PushRecovery({ id, pending, refresh }: { id: string; pending: Report['attempt']; refresh: () => void }) {
  const [report, show] = useState<Report | null>(null)
  const [busy, wait] = useState(false)
  const check = async (finish: boolean) => {
    wait(true)
    const result = await attempt(call<Report>(finish ? 'resolve_push' : 'inspect_push', { id, report: finish ? report : undefined }))
    show(finish ? null : result ?? null)
    wait(false)
    refresh()
  }
  const pr = report?.pull
  return (
    <div className="push-recovery">
      <b>{t.title}</b>
      <p>{pending.branch} · <code>{pending.tip.slice(0, 12)}</code></p>
      {report && <>
        <p>{t.branch[report.state]} <code>{report.head?.slice(0, 12)}</code></p>
        {!!report.other.length && <p>{t.also} {report.other.join(', ')}</p>}
        {pr ? <>
          <button type="button" className="link" onClick={() => openLink(pr.url)}>#{pr.number} · {t.state[pr.state]} · {pr.branch}</button>
          <p>{pr.contains ? t.contains : t.unknown}</p>
        </> : <p>{t.noPull}</p>}
        <p>{t.local(report.local.changed ?? 0, report.local.unsent ?? 0)}</p>
        {!!report.paths.length && <details><summary>{t.files}</summary>{report.paths.join(', ')}</details>}
        <p className="muted">{t.explain}</p>
      </>}
      <div className="repository-ways">
        <Button disabled={busy} onClick={() => void check(false)}>{t.check}</Button>
        {report && <>
          <Button disabled={busy} onClick={() => void check(true)}>{t.finish}</Button>
          <Button disabled={busy} onClick={() => show(null)}>{text.close}</Button>
        </>}
      </div>
    </div>
  )
}
