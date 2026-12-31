import { send } from './send'
import { useId, useLayoutEffect, useRef, useState, type ReactNode } from 'react'
import { call } from '../host'
import { chosenEffort, chosenModel, webOn } from '../chosen'
import { answered, attempt, get, goTo, notify, useApp } from '../store'
import { canGoOn, explain, inSettings, text } from '../text'
import { AskCard } from '../agent/AskCard'
import { Changed } from '../agent/Changed'
import { ToDo } from '../agent/ToDo'
import { Asking, isAsking, Quizzes } from '../cards/Cards'
import { ASK } from '../cards/shapes'
import { Built, Files } from '../files/Files'
import { claimsSend, confirmed } from '../github/report'
import { Work } from '../github/Work'
import { Sent } from '../github/Sent'
import { Did } from '../inside/Did'
import { Played } from '../play/Apps'
import { MemoryNote } from '../memory/Step'
import { SaveCards } from '../skills/SaveCard'
import { useAskedSkill } from '../skills/Used'
import { AnswerBody } from '../panel/Card'
import { readParts } from '../panel/pointed'
import { onPhone } from '../phone/on'
import { Asked, Back, Closed, Decided, Told, Wondering } from '../threads/Between'
import { Started } from '../threads/Started'
import { branch, giverOf } from '../threads/state'
import { canTake } from '../steps/max'
import { told } from '../steps/say'
import { Steps, ThinkingTime, ThoughtClock } from '../steps/Steps'
import { useActivity } from '../steps/useActivity'
import type { Message, OpenChat, Progress } from '../types'
import { Icon } from '../ui/Icon'
import { Nano } from '../ui/Nano'
import { Button, CopyButton, Dialog, IconButton } from '../ui/parts'
import { Sources, WebNote } from '../web/SourceList'
import { withSources } from '../web/sources'
import { useSources } from '../web/state'
import { usePopup } from '../ui/Popup'
import { UsageCard } from './UsageCard'
import { SentChip } from './FileChip'
import { useGoing } from './Going'
import { useStatus } from './status'

const t = text.chat
const { between } = text.threads

async function again(messageId: string, words?: string, without?: string) {
  const model = chosenModel(get())
  if (!model) return
  const open = await attempt(call<OpenChat>('again', { messageId, text: words ?? null, without: without ?? null, model: model.key, effort: chosenEffort(get()), web: webOn(get()) }))
  if (open) answered(open)
  return open
}

/** The words of a question. Long ones are cut, with a button for the rest. */
function Bubble({ words }: { words: string }) {
  const [whole, setWhole] = useState(false)
  const [tall, setTall] = useState(false)
  const body = useRef<HTMLDivElement>(null)
  useLayoutEffect(() => setTall(body.current!.scrollHeight > 330), [words])
  return (
    <div className="bubble">
      <div ref={body} className={tall && !whole ? 'words cut' : 'words'}>{words}</div>
      {tall && <button type="button" className="quiet" onClick={() => setWhole(!whole)}>{whole ? t.less : t.more}</button>}
    </div>
  )
}

export function Question({ m, busy }: { m: Message; busy: boolean }) {
  const menu = usePopup()
  const going = useGoing(m)
  const giver = useApp((s) => (m.writtenBy === 'job' ? giverOf(s, m)?.title : undefined))
  const by = giver ? between.named(giver) : between.other
  const [editing, setEditing] = useState(false)
  const [words, setWords] = useState('')

  // Prometheus asked by itself, when the threads were done
  const itself = (what: ReactNode) => <div className="question by-itself" data-message={m.id}><Told m={m} />{what}</div>
  if (m.writtenBy === 'results') return itself(<Back m={m} />)
  if (m.writtenBy === 'questions') return itself(<Wondering m={m} />)
  if (m.writtenBy === 'reply') return itself(<Decided m={m} />)
  // what the person clicked stands at the end of the answer above
  if (m.writtenBy === 'answers') return m.told.length ? itself(null) : null
  const mine = m.writtenBy !== 'job'
  const said = readParts(m.body)
  const files = m.files.length + said.parts.length > 0 && (
    <div className="chips">
      {m.files.map((f) => <SentChip key={f.id} file={f} />)}
      {said.parts.map((p, n) => <span key={n} className="chip" title={p.code}><Icon name="point" size={16} /><span>{p.name}</span></span>)}
    </div>
  )
  if (editing) {
    const send = () => {
      if (!words.trim() && !m.files.length) return
      going.replace(async () => {
        if (await again(m.id, words.trimEnd() + said.rest)) setEditing(false)
      })
    }
    return (
      <div className="question editing" data-message={m.id}>
        {files}
        <textarea
          autoFocus aria-label={t.edit} value={words} rows={Math.min(14, words.split('\n').length + 1)} onChange={(e) => setWords(e.target.value)}
          onKeyDown={(e) => {
            if (e.key === 'Escape') setEditing(false)
            if (onPhone || e.key !== 'Enter' || e.shiftKey || e.nativeEvent.isComposing) return
            e.preventDefault()
            send()
          }}
        />
        <div className="actions">
          <Button onClick={() => setEditing(false)}>{text.cancel}</Button>
          <Button kind="main" onClick={send}>{t.editSend}</Button>
        </div>
        {going.dialog}
      </div>
    )
  }
  const all = <>
    {files}
    {said.words && <Bubble words={said.words} />}
    <div className="under">
      <span className="question-actions">
        <CopyButton value={said.words} label={t.copyQuestion} />
        <IconButton icon="pen" label={t.edit} disabled={busy} onClick={() => { setWords(said.words); setEditing(true) }} />
        {mine && <IconButton icon="bin" label={text.going.remove} disabled={busy} onClick={going.remove} />}
      </span>
    </div>
  </>
  return (
    <div className={mine ? 'question' : 'question by-itself'} data-message={m.id} onContextMenu={menu.open}>
      {menu.render(<>
        <button className="item" onClick={() => void navigator.clipboard.writeText(window.getSelection()?.toString() || said.words)}>{text.copy}</button>
        <button className="item" disabled={busy} onClick={() => { setWords(said.words); setEditing(true) }}>{t.edit}</button>
        {mine && <button className="item danger" disabled={busy} onClick={going.remove}>{text.going.remove}</button>}
      </>)}
      {going.dialog}
      {m.writtenBy === 'asked' && <small className="muted written-by">{text.did.asked}</small>}
      <Told m={m} />
      <Back m={m} />
      {mine ? all : <Closed line={between.job(by)} why={between.jobWhy}><div className="job"><b>{between.jobHere(by)}</b>{all}</div></Closed>}
    </div>
  )
}

const RESUME = { label: text.github.start.resume, request: text.github.start.request }
const GO_ON = { label: text.going.goOn, request: text.going.goOn }

function Resume({ m, words = RESUME }: { m: Message; words?: typeof RESUME }) {
  const model = useApp(chosenModel)
  const [pending, setPending] = useState(false)
  const [confirm, setConfirm] = useState(false)
  const resume = async () => {
    setConfirm(false)
    if (!model || pending) return
    setPending(true)
    try { await send({ chatId: m.chatId, text: words.request, model }) }
    catch (e) { notify(e) } finally { setPending(false) }
  }
  const disabled = !model || pending || (m.place === 'local' && model.place === 'cloud')
  return <>
    <Button disabled={disabled} onClick={() => m.earlier ? setConfirm(true) : void resume()}>{words.label}</Button>
    {confirm && <Dialog title={text.going.resumeTitle} onClose={() => setConfirm(false)}>
      <h2>{text.going.resumeTitle}</h2>
      <p>{text.going.resumeAbout}</p>
      <div className="actions">
        <Button autoFocus onClick={() => setConfirm(false)}>{text.cancel}</Button>
        <Button kind="danger" disabled={disabled} onClick={() => void resume()}>{words.label}</Button>
      </div>
    </Dialog>}
  </>
}

export function Answer({ m, running, last, busy }: { m: Message; running: Progress | null; last: boolean; busy: boolean }) {
  const menu = usePopup()
  const going = useGoing(m)
  const redo = () => going.replace(() => again(m.id))
  const alias = useApp(s => m.model && s.settings.aliases?.[m.model])
  const place = { m, last, busy }
  const status = useStatus(m, running, isAsking(place))
  const live = !!running
  const asked = useAskedSkill(m)
  const steps = !!m.thinking.trim() || m.steps.length > 0 || !!asked || m.without.length > 0
  const activityId = useId()
  const { from, since, history, open, show, toggle, all, edit, toggleHistory } = useActivity(m, live, last, busy, !!asked, status.words === t.thinking)
  const answer = told(m).answer
  const send = m.steps.findLast((s) => s.tool === 'open_pull_request')
  const unconfirmed = send ? !confirmed(send) && !['asking', 'waiting', 'running'].includes(send.state) : !live && claimsSend(answer)
  const sources = useSources(m)
  const problem = m.problem && explain(m.problem)
  return (
    <article className="answer" aria-label={alias || m.modelName || undefined}
      onContextMenu={e => {
        if (!(e.target as Element).closest('dialog')) menu.open(e)
      }}>
      {menu.render(<>
        <button className="item" onClick={() => void navigator.clipboard.writeText(window.getSelection()?.toString() || withSources(answer, sources))} disabled={!answer && menu.shown && !window.getSelection()?.toString()}>{text.copy}</button>
        {steps && <button className="item" onClick={toggle}>{open ? t.hideSteps : t.showSteps}</button>}
        {!live && <button className="item" disabled={busy} onClick={redo}>{t.again}</button>}
        {!live && <button className="item" onClick={() => void branch(m.id)}>{text.threads.branchHere}</button>}
      </>)}
      <ThoughtClock since={since}>
        <div className="status" role="status">
          <Nano mood={from !== null ? 'think' : status.mood} size={52} place={m.place ?? 'local'} />
          {steps
            ? <button type="button" className="step-line" data-live={live} aria-expanded={open} aria-controls={show ? activityId : undefined} onClick={toggle}>
                {from !== null ? <ThinkingTime /> : status.words}<Icon name={open ? 'down' : 'right'} size={16} />
              </button>
            : <span data-live={live}>{status.words}</span>}
        </div>
        {steps && show && history && <Steps id={activityId} open={open} m={m} live={live} from={from} history={history} all={all} toggle={toggleHistory} edit={last ? edit : null} without={live ? null : { busy, answer: (name) => going.replace(() => again(m.id, undefined, name)) }} />}
      </ThoughtClock>
      <ToDo m={m} live={live} moves={!['ask', 'wait'].includes(status.mood)} />
      {live && canTake(m) && <p className="note">{text.max.hint}</p>}
      {live && m.steps.filter((s) => s.state === 'asking' && s.tool !== ASK).map((s) => <AskCard key={s.id} step={s} m={m} />)}
      {m.memory && <MemoryNote m={m} step={m.memory} />}
      {m.leftOut > 0 && <p className="note">{t.leftOut(m.leftOut)}</p>}
      {m.filesLeft && <p className="note">{text.projects.left(m.filesLeft)}</p>}
      {m.factsLeft > 0 && <p className="note">{text.memory.left(m.factsLeft)}</p>}
      <WebNote m={m} />
      {!live && <Work m={m} />}
      {answer.trim() && (unconfirmed
        ? <details className="repo-response"><summary>{text.github.work.model}</summary><AnswerBody m={m} /></details>
        : <AnswerBody m={m} />)}
      <Built m={m} />
      {!live && <Files m={m} />}
      <Asking {...place} />
      <Quizzes {...place} />
      <SaveCards m={m} />
      {!live && answer.trim() && sources.length > 0 && <Sources list={sources} />}
      {problem && (
        <div className="problem" role="alert">
          <p>{problem.text}</p>
          {problem.detail && <small>{problem.detail}</small>}
          <div className="actions">
            {inSettings(m.problem!) && <Button onClick={() => goTo('settings')}>{text.models.openSettings}</Button>}
            {canGoOn(m.problem!) && last && !busy && !live && <Resume m={m} words={GO_ON} />}
            {m.state === 'failed' && last && <Button disabled={busy} onClick={redo}>{t.again}</Button>}
          </div>
        </div>
      )}
      {!live && last && m.earlier && (
        <div className="earlier">
          <p className="note">{text.going.earlier}</p>
          <Button disabled={busy} onClick={going.bringBack}>{text.going.bringBack}</Button>
        </div>
      )}
      {last && !busy && !live && ['interrupted', 'failed', 'stopped'].includes(m.state) && <Resume m={m} />}
      {going.dialog}
      <Asked m={m} last={last} />
      <Started m={m} />
      {!live && <Played m={m} />}
      {!live && <Did m={m} />}
      {!live && <Sent m={m} />}
      {!live && m.changes && <Changed m={m} changes={m.changes} busy={busy} />}
      {!live && (
        <div className="under">
          {answer.trim() && <CopyButton value={withSources(answer, sources)} label={t.copyAnswer} />}
          <IconButton icon="redo" label={t.again} disabled={busy} onClick={redo} />
          <IconButton icon="branch" label={text.threads.branchHere} onClick={() => void branch(m.id)} />
          <UsageCard m={m} />
          <small className="muted">{alias || m.modelName}</small>
        </div>
      )}
    </article>
  )
}
