import { useState } from 'react'
import { send } from './send'
import { chosenModel } from '../chosen'
import { goTo, notify, useApp } from '../store'
import { canGoOn, explain, inSettings, text } from '../text'
import { AskCard } from '../agent/AskCard'
import { Changed } from '../agent/Changed'
import { ToDo } from '../agent/ToDo'
import { Asking, Quizzes } from '../cards/Cards'
import { ASK } from '../cards/shapes'
import { Built, Files } from '../files/Files'
import { claimsSend, confirmed } from '../github/report'
import { Work } from '../github/Work'
import { Sent } from '../github/Sent'
import { Did } from '../inside/Did'
import { Played } from '../play/Apps'
import { MemoryNote } from '../memory/Step'
import { SaveCards } from '../skills/SaveCard'
import { AnswerBody } from '../panel/Card'
import { Asked } from '../threads/Between'
import { Started } from '../threads/Started'
import { canTake } from '../steps/max'
import type { Message } from '../types'
import { Button, Dialog } from '../ui/parts'
import { Sources, WebNote } from '../web/SourceList'
import type { AnswerActions } from './AnswerActions'

const t = text.chat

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

/** Body, notices and interactive cards stay attached to their own record, also after
 * the model goes on from a question. Only a short plain lead-in can move into history. */
export function AnswerContent({ actions, live, last, moves, introInHistory = false }: { actions: AnswerActions; live: boolean; last: boolean; moves: boolean; introInHistory?: boolean }) {
  const { m, busy, going, redo, answer, sources } = actions
  const place = { m, busy, last }
  const send = m.steps.findLast((s) => s.tool === 'open_pull_request')
  const unconfirmed = send ? !confirmed(send) && !['asking', 'waiting', 'running'].includes(send.state) : !live && claimsSend(answer)
  const problem = m.problem && explain(m.problem)
  return <>
    <ToDo m={m} live={live} moves={moves} />
    {live && canTake(m) && <p className="note">{text.max.hint}</p>}
    {live && m.steps.filter((s) => s.state === 'asking' && s.tool !== ASK).map((s) => <AskCard key={s.id} step={s} m={m} />)}
    {m.memory && <MemoryNote m={m} step={m.memory} />}
    {m.leftOut > 0 && <p className="note">{t.leftOut(m.leftOut)}</p>}
    {m.filesLeft && <p className="note">{text.projects.left(m.filesLeft)}</p>}
    {m.factsLeft > 0 && <p className="note">{text.memory.left(m.factsLeft)}</p>}
    <WebNote m={m} />
    {!live && <Work m={m} />}
    {!introInHistory && answer.trim() && (unconfirmed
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
  </>
}
