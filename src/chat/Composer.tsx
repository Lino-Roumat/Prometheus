import { useEffect, useLayoutEffect, useRef, useState } from 'react'
import { asProblem, call } from '../host'
import { goThere } from '../inside/go'
import { ModelButton } from '../phone/ModelButton'
import { onPhone } from '../phone/on'
import { Plus } from '../links/Plus'
import { answerCard, askedBy } from '../cards/state'
import { chosenModel } from '../chosen'
import { attempt, get, notify, useApp } from '../store'
import { text } from '../text'
import type { FileInfo } from '../types'
import { projectOf } from '../projects/state'
import { useCommands } from '../skills/Commands'
import { StaysAsk } from '../skills/StaysAsk'
import { IconButton } from '../ui/parts'
import { ContextRing } from './ContextRing'
import { EffortMenu } from './EffortMenu'
import { FileChip } from './FileChip'
import { accepted, changeDraft, drafts, useDraft, whileSending, wordsLeft, type Draft } from './drafts'
import { discardSetup, saveSetup } from './setupDraft'
import { useDrop } from './drop'
import { Scan, destination } from './Scan'
import { addFile } from './files'
import { ModelMenu } from './ModelMenu'
import { ReadOnly } from './ReadOnly'
import { send as ask } from './send'
import { Start } from '../github/Start'
import { repositoryRequest } from '../github/request'
import { Globe } from '../web/Globe'

/** With a project and no chat, it begins a conversation there. */
export function Composer({ chatId, projectId, placeholder }: { chatId?: string; projectId?: string; placeholder: string }) {
  const id = chatId ?? (projectId && `new:${projectId}`) ?? 'new'
  const draft = useDraft(id)
  const destinationId = useRef(id)
  const inFlight = useRef(false)
  const [setup, setSetup] = useState(false)
  const [reading, setReading] = useState(0)
  const [sending, setSending] = useState(false)
  /** Where the person writes. */
  const [at, setAt] = useState(0)
  /** Where they go on, once the words are changed for them. */
  const goTo = useRef<number | null>(null)
  /** The command of a skill that so far no online model could read. */
  const [stays, setStays] = useState<string | null>(null)
  const opening = useApp((s) => s.opening)
  const model = useApp(chosenModel)
  const empty = useApp(s => s.sources && !s.sources.some(source => source.models.length))
  const settings = useApp(s => s.settings)
  const afterLocal = useApp((s) => !!chatId && s.open?.chat.id === chatId && s.open.messages.at(-1)?.place === 'local')
  const busy = useApp((s) => !!chatId && s.busy.includes(chatId))
  const inProject = useApp((s) => projectId ?? (chatId ? s.chats.find((c) => c.id === chatId)?.projectId : null) ?? null)
  const folder = useApp((s) => projectOf(s, projectId ?? s.open?.chat.projectId)?.folder)
  const cannot = model && !model.tools && folder ? text.agent.folder.noTools(model.name) : null
  const fromHere = draft.files.find((f) => f.link?.local)
  const area = useRef<HTMLTextAreaElement>(null)
  const picker = useRef<HTMLInputElement>(null)

  const change = (next: (d: Draft) => Draft) => {
    const key = destinationId.current
    changeDraft(key, d => {
      const n = next(d)
      if (key === 'new' && d.words !== n.words) void discardSetup().catch(notify)
      return n
    })
  }
  // on a phone that would bring up the keyboard before anything was read, and beside others only one is in use
  useEffect(() => {
    if (onPhone || (chatId && (get().open?.chat.id ?? chatId) !== chatId)) return
    area.current?.focus()
    // behind what is there already
    area.current?.setSelectionRange(draft.words.length, draft.words.length)
  }, [])
  useLayoutEffect(() => {
    const a = area.current!
    a.style.height = 'auto'
    a.style.height = `${a.scrollHeight}px`
    // at once, because the person may write on already
    if (goTo.current !== null) a.setSelectionRange(goTo.current, goTo.current)
    goTo.current = null
  }, [draft.words])

  const [pages, queue] = useState<File[]>([])
  const page = pages[0]
  const setPage = (file: File) => queue(files => [...files, file])
  const scanned = draft.files.some(f => f.kind === 'image' && /\.pdf-p\d+\.jpg$/i.test(f.name))
  const put = (info: FileInfo) => change((d) => ({ ...d, files: [...d.files, info] }))
  const attach = (files: Iterable<File>) => {
    if (get().opening) return
    for (const f of files) {
      setReading((n) => n + 1)
      addFile(f, !!folder)
        .then(put, e => {
          if (asProblem(e).code === 'pdf_no_text') setPage(f)
          else notify(e)
        })
        .finally(() => setReading((n) => n - 1))
    }
  }

  const over = useDrop(attach)

  const question = useApp((s) => s.asking.find((q) => q.chat === chatId))
  const asks = useApp((s) => askedBy(s, question?.step))
  /** While a step waits for a yes or for an answer, what is typed is that. */
  const instead = async (step: string) => {
    if (sending || !draft.words.trim()) return
    setSending(true)
    await whileSending(id, draft, async () => {
      const said = asks ? await answerCard(asks, { words: draft.words }) : await attempt(call('reply', { id: step, yes: false, words: draft.words }).then(() => true))
      if (said) change((d) => ({ ...d, words: wordsLeft(id, draft) }))
    })
    setSending(false)
  }

  const ready = !!model && (!scanned || model.vision) && !busy && !sending && !reading && (!!draft.words.trim() || draft.files.length > 0)
  const send = async (destination?: string, picked = false) => {
    if (get().opening) return
    if (question) return instead(question.step)
    if (!ready || inFlight.current) return
    inFlight.current = true
    setSending(true)
    try {
      if (!picked && id === 'new' && !onPhone && repositoryRequest(draft.words)) {
        await saveSetup(draft.words.trim())
        if (drafts.get(id)?.words === draft.words) setSetup(true)
        return
      }
      await whileSending(id, draft, () => ask({ desktopDraft: onPhone ? undefined : id, chatId, projectId: destination ?? projectId, text: draft.words, files: draft.files.map((f) => f.id), skill: draft.skill, model }, chat => {
        accepted(id, draft, chat)
        destinationId.current = chat
        if (id === 'new') void discardSetup(draft.words.trim()).catch(notify)
      }))
      setSetup(false)
    } catch (e) {
      // nothing was sent, so the words stay in the box
      const p = asProblem(e)
      if (p.code === 'skill_stays' && p.app) setStays(p.app)
      else notify(p)
    } finally {
      inFlight.current = false
      setSending(false)
    }
  }

  /** Changes the words, and goes on writing at their end or at a place in them. */
  const write = (words: string, to = words.length) => {
    if (words === draft.words) area.current?.setSelectionRange(to, to)
    else goTo.current = to
    change((d) => ({ ...d, words }))
    setAt(to)
    // what was open gives the focus back first
    requestAnimationFrame(() => area.current?.focus())
  }
  const commands = useCommands({ words: draft.words, at, folder: !!folder, off: !!question, onWords: write })

  return (
    <div className="composer" data-over={over} inert={opening} aria-busy={opening}>
      {empty && !chatId && <button className="link" type="button" onClick={() => goThere({ view: 'settings', part: 'models' })}>{text.models.setup}</button>}
      {model?.place === 'cloud' && !busy && <details className="muted">
        <summary>{text.box.leaves(model.sourceName)}</summary>
        <small>{text.box.sent} {inProject && text.box.projectSent(settings.lookAcross !== false)} {text.box.factsSent(settings.memory !== false && !!settings.memoryCloud)}</small>
      </details>}
      <ReadOnly chatId={chatId} busy={busy} onAllowed={() => area.current?.focus()} />
      {page && <Scan file={page} model={model} close={() => queue(files => files.slice(1))} put={put} />}
      {scanned && <p className="muted" role="status">{destination(model)}</p>}
      {(draft.files.length > 0 || reading > 0) && (
        <div className="chips">
          {draft.files.map((f) => <FileChip key={f.id} file={f} onRemove={() => change((d) => ({ ...d, files: d.files.filter((x) => x.id !== f.id) }))} />)}
          {reading > 0 && <span className="muted">{text.box.reading}</span>}
        </div>
      )}
      {afterLocal && model?.place === 'cloud' && !busy && <p className="cannot" role="status">{text.box.cloudStart}</p>}
      {model?.place === 'cloud' && fromHere && <p className="cannot" role="status">{text.links.local(fromHere.name)}</p>}
      {cannot && <p className="cannot">{cannot}</p>}
      <textarea
        ref={area} disabled={opening} rows={1} aria-label={text.box.label} placeholder={over ? text.box.drop : asks ? text.cards.ask.instead : question ? text.agent.ask.instead : placeholder} value={draft.words}
        onChange={(e) => { const words = e.target.value; setAt(e.target.selectionStart); change((d) => ({ ...d, words })) }}
        onSelect={(e) => setAt(e.currentTarget.selectionStart)}
        onKeyDown={(e) => {
          if (commands.onKey(e)) return
          // while composing accents or Chinese characters, Enter belongs to the keyboard, and on a phone always
          if (onPhone || e.key !== 'Enter' || e.shiftKey || e.nativeEvent.isComposing) return
          e.preventDefault()
          void send()
        }}
        onPaste={(e) => {
          if (!e.clipboardData.files.length || e.clipboardData.types.includes('text/plain')) return
          e.preventDefault()
          attach(e.clipboardData.files)
        }}
      />
      <div className="box-row">
        <Plus picker={picker} chatId={chatId} projectId={inProject} onLink={put} onSkill={() => write(`/ ${draft.words.replace(/^\/\S*\s*/, '')}`.trimEnd(), 1)} />
        <input ref={picker} type="file" multiple hidden onChange={(e) => { if (e.target.dataset.page && e.target.files?.[0]) setPage(e.target.files[0]); else attach([...e.target.files!]); e.target.value = '' }} />
        <Globe />
        <span className="space" />
        {!onPhone && <EffortMenu />}
        <ContextRing chatId={chatId} model={model?.key} />
        {onPhone ? <ModelButton /> : <ModelMenu />}
        {busy && !(question && draft.words.trim())
          ? <IconButton className="send" icon="stop" label={text.box.stop} onClick={() => void call('stop', { id: chatId }).catch(notify)} />
          : <IconButton className="send" icon="up" label={text.box.send} disabled={question ? sending : !ready} onClick={() => void send()} />}
      </div>
      {setup && <Start words={draft.words} send={p => send(p, true)} close={() => {
        setSetup(false)
        void discardSetup().catch(notify)
      }} />}
      {commands.list}
      {stays && <StaysAsk name={stays} onYes={() => void send()} onClose={() => setStays(null)} />}
    </div>
  )
}
