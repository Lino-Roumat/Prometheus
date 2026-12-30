import { useLayoutEffect, useMemo, useRef, useState } from 'react'
import { searchable } from '../creations/state'
import { asProblem, call } from '../host'
import { FILE } from '../files/item'
import { openCreation, openFile } from '../panel/state'
import { onPhone } from '../phone/on'
import { openChat, openProject, reach, show, useApp } from '../store'
import { explain, text } from '../text'
import { Icon } from '../ui/Icon'
import { Dialog, FindBox, IconButton } from '../ui/parts'
import { SearchFilters } from './SearchFilters'
import { indexCreations, initial, matchCreations, ranked, scopeFor, type Hit, type Page } from './workspace'

const t = text.search
const icons = { chat: 'speech', message: 'speech', document: 'file', project: 'projects', note: 'pen', creation: 'creations' } as const

function visit(hit: Hit, query: string) {
  const { kind, id, projectId, chatId, messageId, title, excerpt, ref } = hit
  if (kind === 'project') return openProject(id)
  if (kind === 'document' && projectId && !chatId) return openProject(projectId, id)
  if (kind === 'creation' && projectId && id.startsWith(FILE)) return openProject(projectId, id.slice(FILE.length))
  if (!chatId) return
  if (kind === 'creation' && ref) return void openCreation(chatId, ref)
  if (!messageId) return void openChat(chatId)
  void reach(chatId, (open) => {
    const message = open.messages.find((m) => m.id === messageId)
    if (kind === 'document' && message?.files.some((f) => f.id === id)) openFile(chatId, id, false)
    show(open, message ? { chatId, messageId, title, excerpt: excerpt || title, query } : undefined)
  })
}

type Index = ReturnType<typeof indexCreations>
interface Loading { key: string; result: Promise<Index | undefined> }

export function Search({ onClose }: { onClose: () => void }) {
  const [words, setWords] = useState('')
  const [filters, setFilters] = useState(initial)
  const [found, setFound] = useState<Hit[] | null>(null)
  const [looking, setLooking] = useState(false)
  const [failure, setFailure] = useState('')
  const [retry, setRetry] = useState(0)
  const submitted = useRef(false)
  const index = useRef<Loading | null>(null)
  const chats = useApp((s) => s.chats)
  const projects = useApp((s) => s.projects)
  const byChat = useMemo(() => new Map(chats.map((c) => [c.id, c])), [chats])
  const byProject = useMemo(() => new Map(projects.map((p) => [p.id, p])), [projects])
  const reset = () => {
    submitted.current = false
    setFailure('')
    setFound(null)
    setLooking(false)
  }
  const go = (hit: Hit) => {
    onClose()
    visit(hit, words)
  }
  useLayoutEffect(() => () => { index.current = null }, [])
  // Keep the search responsive while Creations is read in batches. Keystrokes
  // share that work, but never reuse it after a change of project or revision.
  useLayoutEffect(() => {
    if (!words.trim()) {
      index.current = null
      return
    }
    setFound(null)
    let old = false
    const scope = scopeFor(filters)
    const include = filters.kind === 'all' || filters.kind === 'creation'
    if (!include) index.current = null
    const wait = setTimeout(async () => {
      try {
        const { rows, revision } = await call<Page>('search', { text: words, scope })
        if (old) return
        const base = ranked(rows, words)
        if (!include && submitted.current && base[0]) return go(base[0])
        if (!include) return setFound(base)
        setLooking(true)
        if (base.length) setFound(base)
        const key = JSON.stringify([revision, filters.project])
        if (index.current?.key !== key) {
          const loading: Loading = { key, result: Promise.resolve(undefined) }
          index.current = loading
          loading.result = searchable(filters.project, revision, () => index.current === loading)
            .then((items) => items && indexCreations(items))
        }
        const items = await index.current.result
        if (old || !items) return
        const made = matchCreations(items, words, scope, new Map(chats.map((c) => [c.id, c.projectId])))
        // a file of a project that a model wrote is among the documents already
        const there = new Set(base.map((hit) => FILE + hit.id))
        const files = new Map(items.filter(i => i.meta.inFiles).map(i => [i.meta.id, i.meta]))
        const visible = base.flatMap(hit => {
          if (hit.kind !== 'creation') return [hit]
          const file = files.get(hit.id)
          return file ? [{ ...hit, archived: file.archived }] : []
        })
        const complete = ranked([...visible, ...made.filter(hit => !hit.id.startsWith(FILE) && !there.has(hit.id))], words)
        if (submitted.current && complete[0]) go(complete[0])
        else setFound(complete)
      } catch (e) {
        if (!old) {
          index.current = null
          submitted.current = false
          setFailure(explain(asProblem(e)).text)
        }
      } finally {
        if (!old) setLooking(false)
      }
    }, 75)
    return () => {
      old = true
      clearTimeout(wait)
    }
  }, [words, filters, retry, chats, projects])
  const submit = () => {
    if (found?.[0]) go(found[0])
    else if (!found && words.trim()) {
      submitted.current = true
      if (failure) {
        setFailure('')
        setRetry((n) => n + 1)
      }
    }
  }
  return (
    <Dialog title={t.title} onClose={onClose} className="search" typing>
      <form onSubmit={(e) => { e.preventDefault(); submit() }}>
        {onPhone && <IconButton icon="back" size={22} label={text.phone.back} onClick={onClose} />}
        <FindBox typing label={t.placeholder} value={words} onChange={(v) => { reset(); setWords(v) }} />
      </form>
      <SearchFilters value={filters} change={(next) => { reset(); setFilters(next) }} />
      {(found || failure || looking) && (
        <div className="results">
          {failure && <p role="alert">{failure}</p>}
          {found?.map((hit) => {
            const project = hit.projectId && byProject.get(hit.projectId)
            const away = hit.archived || (project && project.archived) || (hit.chatId && byChat.get(hit.chatId)?.archived)
            const where = [t.labels[hit.kind], hit.kind !== 'project' && project && project.name, text.projects.when(hit.updatedAt), away && text.archive.is]
            return (
              <button key={hit.kind + hit.id} type="button" className="item" onClick={() => go(hit)}>
                <Icon name={icons[hit.kind]} size={18} />
                <span>
                  <b>{hit.title}</b>
                  {hit.excerpt && <small>{hit.excerpt}</small>}
                  <small className="where">{where.filter(Boolean).join(' · ')}</small>
                </span>
              </button>
            )
          })}
          {looking && <p role="status" className="muted">{t.looking}</p>}
          {!looking && !failure && found?.length === 0 && <p className="muted">{t.none}</p>}
        </div>
      )}
    </Dialog>
  )
}
