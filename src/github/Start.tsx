import { useState } from 'react'
import { asProblem, call } from '../host'
import { notify, useApp } from '../store'
import { put } from '../projects/state'
import { text } from '../text'
import type { Problem, Project } from '../types'
import { Button, Dialog, FindBox } from '../ui/parts'
import { ConnectGitHub, useRepos, Wrong } from './Connect'
import { downloadRepo, openLink, useGitHub } from './state'
import { matches } from './request'

const t = text.github.start
type Props = { words: string; close: () => void; send: (project?: string) => Promise<void> }

export function Start(props: Props) {
  const status = useGitHub()
  const [connect, setConnect] = useState(false)
  if (connect) return <ConnectGitHub onClose={() => setConnect(false)} />
  if (status?.login) return <Choose {...props} key={status.login} choose={status.choose} />
  return <Dialog title={t.title} onClose={props.close}>
    <h2>{t.title}</h2><p>{t.about}</p>
    <div className="actions">
      <Button onClick={props.close}>{text.cancel}</Button>
      <Button onClick={() => void props.send()}>{t.skip}</Button>
      <Button kind="main" onClick={() => setConnect(true)}>{text.github.connect}</Button>
    </div>
  </Dialog>
}

function Choose({ words, close, send, choose }: Props & { choose: string }) {
  const { repos, problem, retry } = useRepos()
  const projects = useApp(s => s.projects)
  const [find, search] = useState('')
  const [selected, select] = useState('')
  const [active, setActive] = useState<string | null>(null)
  const [failed, setFailed] = useState<Problem | null>(null)
  const busy = active !== null
  const suggestions = matches(words, repos ?? [])
  const list = find ? repos?.filter(r => r.name.toLowerCase().includes(find.toLowerCase())) : suggestions.length ? suggestions : repos
  const name = problem ? undefined : list?.find(r => r.name === selected)?.name
  const options = projects.filter(p => !p.archived && (!p.repo || p.repo.name.toLowerCase() === name?.toLowerCase()))
  const go = async (p?: Project) => {
    if (!name || busy) return
    const id = p?.id ?? ''
    setFailed(null)
    setActive(id)
    try {
      let linked = p
      if (!p?.folder) linked = await downloadRepo(id, name, setFailed) ?? undefined
      else if (!p.repo) {
        linked = await call<Project>('link_repo', { id, repo: name })
        put(linked)
      }
      if (linked?.folder && linked.repo?.name.toLowerCase() === name.toLowerCase()) await send(linked.id)
    } catch (e) { setFailed(asProblem(e)) } finally { setActive(null) }
  }
  const downloading = useApp(s => active !== null && s.downloads[active])
  return <Dialog title={t.title} onClose={close} locked={busy}>
    <h2>{t.title}</h2>
    <p>{t.about}</p>
    {!busy && <>
      {failed && <Wrong problem={failed} />}
      <FindBox label={text.github.picker.find} value={find} onChange={v => { search(v); select('') }} />
      {problem ? <><Wrong problem={problem} /><Button onClick={retry}>{text.github.code.again}</Button></> : !repos ? <p role="status">{text.github.allow.looking}</p> : <>
        {!find && !suggestions.length && <p>{t.missing}</p>}
        <div className="pick-list">
          {list?.map(r => <button type="button" className="item" aria-pressed={name === r.name} key={r.name} onClick={() => select(r.name)}>{r.name}</button>)}
        </div>
      </>}
      <button type="button" className="link" onClick={() => openLink(choose)}>{text.github.picker.missing}</button>
      {name && <>
        <h3>{name}</h3>
        <p>{t.folder}</p>
        <div className="pick-list">
          {options.map(p => <button type="button" className="item" key={p.id} onClick={() => void go(p)}>
            {t.use(p.name, !!p.folder, !!p.repo)}{p.folder && <small>{p.folder}</small>}
          </button>)}
        </div>
        <Button kind="main" onClick={() => void go()}>{t.create}</Button>
      </>}
      <div className="actions">
        <Button onClick={close}>{text.cancel}</Button>
        <Button onClick={() => void send()}>{t.skip}</Button>
      </div>
    </>}
    {busy && <p role="status">{t.working}</p>}
    {downloading && <Button onClick={() => void call('stop_download', { id: active }).catch(notify)}>{text.github.project.stop}</Button>}
  </Dialog>
}
