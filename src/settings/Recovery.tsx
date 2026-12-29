import { useEffect, useState } from 'react'
import { asProblem, shell } from '../host'
import { flushDrafts } from '../chat/drafts'
import { attempt } from '../store'
import { explain, text } from '../text'
import { copyDate } from '../text/recovery'
import { Ask, Button, Dialog, IconButton } from '../ui/parts'
import { attached } from '../updates/restart'
import './recovery.css'

const t = text.recovery
interface Copy {
  name: string
  kind: keyof typeof t.kind
  bytes: number | null
}
interface Result {
  copy: Copy
  chats: number
  messages: number
  projects: number
  files: number
  versions: number
  saved: number
  omitted: number
  included: { name: string; owner: string; versions: number; extracted: boolean }[]
  outside: { kind: keyof typeof t.external; owner: string | null; name: string; status: keyof typeof t.status }[]
}

function Report({ result: r, made }: { result: Result; made: boolean }) {
  const absent = r.outside.filter((item) => item.status === 'missing').length
  const unknown = r.outside.filter((item) => item.status === 'unknown').length
  return (
    <section className="recovery-report" aria-label={t.passed}>
      <strong role="status">{made ? t.created : t.passed}</strong>
      <small>{r.copy.name}</small>
      <p>{t.counts(r.chats, r.messages, r.projects, r.files, r.versions, r.saved)}</p>
      {r.omitted > 0 && <p className="caution">{t.omitted(r.omitted)}</p>}
      {r.included.length > 0 && <details>
        <summary>{t.included(r.included.length)}</summary>
        <ul>{r.included.map((file, i) => <li key={i}>
          <span>{file.owner} / {file.name}</span>
          {file.extracted && <small>{t.extracted}</small>}
          {file.versions > 0 && <small>{t.versions(file.versions)}</small>}
        </li>)}</ul>
      </details>}
      {absent > 0 && <b className="caution">{t.missing(absent)}</b>}
      {unknown > 0 && <b className="caution">{t.unchecked(unknown)}</b>}
      {r.outside.length > 0 && <details open={absent + unknown > 0}>
        <summary>{t.outside}</summary>
        <p className="muted">{t.location}</p>
        <ul>{r.outside.map((item, i) => <li key={i}>
          <span>{t.external[item.kind]} · {item.owner && <>{item.owner} / </>}{item.name}</span>
          <small className={item.status === 'present' ? '' : 'caution'}>{t.status[item.status]}</small>
        </li>)}</ul>
      </details>}
    </section>
  )
}

interface Second {
  folder: string
  busy: boolean
  failed: boolean
  missed: string[]
  uncertain: boolean
  legacy: boolean
  last: { name: string; time: number; captured: number | null } | null
}

function SecondFolder({ busy, refresh }: { busy: boolean; refresh: Result | null }) {
  const [folder, setFolder] = useState<Second | null>(null)
  const [action, setAction] = useState<'choose' | 'test' | 'retry' | null>(null)
  const [error, fail] = useState('')
  const [tested, show] = useState<Result | null>(null)
  useEffect(() => {
    if (action || busy) return
    let active = true
    let timer: ReturnType<typeof setTimeout> | undefined
    const read = async () => {
      try {
        const status = await shell<Second | null>('second_status')
        if (!active) return
        setFolder(status)
        fail((old) => old === t.statusError ? '' : old)
        timer = setTimeout(read, status?.busy ? 500 : 2500)
      } catch {
        if (active) { fail(t.statusError); timer = setTimeout(read, 2500) }
      }
    }
    void read()
    return () => { active = false; clearTimeout(timer) }
  }, [action, busy, refresh])
  useEffect(() => { show(null); fail('') }, [refresh])

  async function choose(remove: boolean) {
    setAction('choose')
    fail('')
    show(null)
    try { setFolder(await shell<Second | null>('second_folder', { remove })) }
    catch { fail(t.chooseError) }
    finally { setAction(null) }
  }
  async function retry(name: string) {
    setAction('retry')
    fail('')
    show(null)
    try { setFolder(await shell<Second>('retry_second', { name })) }
    catch { fail(t.retryError) }
    finally { setAction(null) }
  }
  async function test() {
    setAction('test')
    fail('')
    show(null)
    try { show(await shell<Result>('test_second')) }
    catch { fail(t.testError) }
    finally { setAction(null) }
  }
  const locked = busy || !!action || folder?.busy
  return (
    <section className="recovery-report" aria-label={t.second}>
      <strong>{t.second}</strong>
      <p className="muted">{t.secondAbout}</p>
      {folder && <>
        <code>{folder.folder}</code>
        {folder.last ? <>
          <span>{t.last(new Date(folder.last.time).toLocaleString('en'))}</span>
          <small>{folder.last.name}</small>
          {folder.last.captured && <small>{t.captured(new Date(folder.last.captured).toLocaleString('en'))}</small>}
        </> : <span>{t.never}</span>}
        {folder.uncertain && <p className="caution">{t.uncertain}</p>}
        {folder.legacy && <p className="caution">{t.legacy}</p>}
        {!!folder.missed.length && <>
          <p className="caution">{t.missed}</p>
          {folder.missed.map((name) => <div key={name} className="actions">
            <small>{name}</small>
            <Button disabled={locked} onClick={() => void retry(name)}>{t.retry}</Button>
          </div>)}
        </>}
        {folder.busy || action === 'retry' ? <p aria-live="polite">{t.saving}</p>
          : folder.failed && <p className="caution" role="alert">{t.unavailable}</p>}
      </>}
      <div className="actions">
        <Button disabled={locked} onClick={() => void choose(false)}>{folder ? t.change : t.choose}</Button>
        {folder?.last && <Button disabled={locked} onClick={() => void test()}>{t.testSecond}</Button>}
        {folder && <Button disabled={locked} onClick={() => void choose(true)}>{t.remove}</Button>}
      </div>
      {action === 'test' && <p role="status">{t.checking}</p>}
      {error && <p role="alert" className="caution">{error}</p>}
      {tested && tested.copy.name === folder?.last?.name && <Report result={tested} made={false} />}
    </section>
  )
}

export function Recovery({ close }: { close: () => void }) {
  const [copies, list] = useState<Copy[] | null>(null)
  const [selected, select] = useState('')
  const [result, show] = useState<Result | null>(null)
  const [doing, say] = useState('')
  const [asking, ask] = useState(false)
  const [made, creating] = useState(false)
  const [problem, fail] = useState('')
  useEffect(() => {
    void shell<Copy[]>('saved_copies').then((items) => {
      list(items)
      select(items[0]?.name ?? '')
    }).catch((e) => { list([]); fail(explain(asProblem(e)).text) })
  }, [])
  const busy = !!doing
  async function check(name: string | null) {
    say(t.checking)
    creating(name === null)
    show(null)
    fail('')
    try {
      const report = await shell<Result>('check_copy', { selected: name })
      list((items) => [report.copy, ...(items ?? []).filter((c) => c.name !== report.copy.name)])
      select(report.copy.name)
      show(report)
    } catch (e) {
      const p = asProblem(e)
      fail(`${t.failed} ${p.code === 'damaged' ? t.damaged : explain(p).text}`)
    } finally { say('') }
  }
  /** The core gets the backup ready and restarts Prometheus, which then opens with it. */
  async function goBack() {
    show(null)
    fail('')
    if (attached()) return fail(explain({ code: 'update_files' }).text)
    say(t.preparing)
    try {
      await flushDrafts()
      await shell('use_copy', { selected })
      say(t.restarting)
    } catch (e) {
      const p = asProblem(e)
      fail(`${t.useFailed} ${p.code === 'damaged' ? t.damaged : explain(p).text}`)
      say('')
    }
  }
  return (
    <Dialog title={t.title} onClose={close} className="recovery" locked={busy}>
      <header><h2>{t.title}</h2><IconButton icon="close" label={text.close} disabled={busy} onClick={close} /></header>
      <p>{t.intro}</p>
      <p className="muted">{t.scope} {t.excluded}</p>
      {copies === null ? <p>{t.loading}</p> : copies.length ?
        <select aria-label={t.select} value={selected} disabled={busy} onChange={(e) => { select(e.target.value); show(null); fail('') }}>
          {copies.map((c) => <option key={c.name} value={c.name}>{t.kind[c.kind]} · {copyDate(c.name)}{c.bytes !== null && ` · ${t.size(c.bytes)}`}</option>)}
        </select> : !problem && <p>{t.empty}</p>}
      <div className="actions">
        <Button kind="main" disabled={!selected || busy} onClick={() => ask(true)}>{t.use}</Button>
        <Button disabled={!selected || busy} onClick={() => void check(selected)}>{t.check}</Button>
        <Button disabled={!copies || busy} onClick={() => void check(null)}>{t.create}</Button>
        <Button disabled={busy} onClick={() => void attempt(shell('open_copies'))}>{text.settings.openFolder}</Button>
      </div>
      {busy && <p role="status">{doing}</p>}
      {problem && <p role="alert" className="caution">{problem}</p>}
      {result && <Report result={result} made={made} />}
      <p className="muted">{t.keep}</p>
      <SecondFolder busy={busy} refresh={result} />
      <details><summary>{t.steps}</summary><p>{t.how}</p></details>
      {asking && <Ask title={t.useAsk(copyDate(selected))} about={t.useAbout} yes={t.use} onYes={() => void goBack()} onClose={() => ask(false)} />}
    </Dialog>
  )
}
