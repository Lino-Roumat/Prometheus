import { Fragment, useId, useLayoutEffect, useRef, useState, type ReactNode } from 'react'
import { useApp } from '../store'
import { text } from '../text'
import { isAsking } from '../cards/Cards'
import { useAskedSkill } from '../skills/Used'
import { readParts } from '../panel/pointed'
import { onPhone } from '../phone/on'
import { Back, Closed, Decided, Told, Wondering } from '../threads/Between'
import { giverOf } from '../threads/state'
import { StepRows, Steps, ThinkingTime, ThoughtClock } from '../steps/Steps'
import { useActivity } from '../steps/useActivity'
import type { Message, Progress } from '../types'
import { Icon } from '../ui/Icon'
import { Nano } from '../ui/Nano'
import { Button, CopyButton, IconButton } from '../ui/parts'
import { usePopup } from '../ui/Popup'
import { SentChip } from './FileChip'
import { useGoing } from './Going'
import { useStatus } from './status'
import { again, AnswerFooter, useAnswerActions } from './AnswerActions'
import { AnswerContent } from './AnswerContent'
import type { EarlierPart } from './continuations'
import { historyOf, previousHistory } from '../steps/history'
import { told } from '../steps/say'
import { RepositoryWork, useLinkedRepository } from '../github/Work'
import { filesWarnings } from './groupedWarnings'

const t = text.chat
const { between } = text.threads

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

/** A reopened card can continue with a different model. Its Nano is not the author
 * of earlier content. Keep that provenance even when the earlier usage is unknown. */
function EarlierModel({ m, alias, current }: { m: Message; alias: string | null | undefined; current: Message }) {
  if (m.model === current.model && m.place === current.place) return null
  const by = [alias || m.modelName || m.model, m.place && text.place[m.place]].filter(Boolean).join(' · ')
  return <small className="former-model muted">{t.earlierModel(by)}</small>
}

function EarlierSteps({ part, history, busy, current }: { part: EarlierPart; history: ReturnType<typeof historyOf>; busy: boolean; current: Message }) {
  const actions = useAnswerActions(part.m, busy)
  return <div onContextMenu={actions.contextMenu}>
    {actions.items(false, undefined, t.earlierActions)}
    {actions.going.dialog}
    <EarlierModel m={part.m} alias={actions.alias} current={current} />
    <StepRows m={part.m} live={false} last={false} without={actions.without} parts={history.parts}
      question={part.question} questionMenu={actions.openMenu} />
  </div>
}

function EarlierContent({ m, busy, current, filesWarning }: { m: Message; busy: boolean; current: Message; filesWarning: string }) {
  const actions = useAnswerActions(m, busy)
  return <div className="earlier-record" data-message={m.id} onContextMenu={actions.contextMenu}>
    {actions.items(false, undefined, t.earlierActions)}
    <EarlierModel m={m} alias={actions.alias} current={current} />
    <AnswerContent actions={actions} live={false} last={false} moves={false} filesWarning={filesWarning} introInHistory={told(m).intro !== undefined} />
  </div>
}

interface In {
  m: Message
  running: Progress | null
  last: boolean
  busy: boolean
  earlier: EarlierPart[]
  before: (m: Message) => ReactNode
  after: (m: Message, next?: Message) => ReactNode
}

export function Answer({ m, running, last, busy, earlier, before, after }: In) {
  const actions = useAnswerActions(m, busy)
  const live = !!running
  const status = useStatus(m, running, isAsking({ m, last, busy }), earlier)
  const asked = useAskedSkill(m)
  const linked = useLinkedRepository()
  const savedChanges = !live && linked && m.changes?.changes.some(c => c.path !== '.git' && !c.path.startsWith('.git/'))
  const steps = !!savedChanges || earlier.length > 0 || !!m.thinking.trim() || m.steps.length > 0 || !!asked || m.without.length > 0
  const activityId = useId()
  const { from, since, history, open, show, toggle } = useActivity(m, live, last, busy, !!asked, status.words === t.thinking)
  const records = [...earlier.map(p => p.m), m]
  const warnings = filesWarnings(records)
  const previous = open ? earlier.map(part => ({ part, history: previousHistory(part.m, part.skill) })) : []
  return (
    <article className="answer" aria-label={actions.alias || m.modelName || undefined} data-message={m.id}
      data-contains={earlier.length ? earlier.flatMap(p => [p.m.id, p.marker.id]).join(' ') : undefined} onContextMenu={actions.contextMenu}>
      {actions.items(live, steps ? { open, toggle } : undefined)}
      <ThoughtClock since={since}>
        <div className="status" role="status">
          <Nano mood={from !== null ? 'think' : status.mood} size={52} place={m.place ?? 'local'} />
          {steps
            ? <button type="button" className="step-line" data-live={live} aria-expanded={open} aria-controls={open ? activityId : undefined} onClick={toggle}>
                {from !== null ? <ThinkingTime /> : status.words}<Icon name={open ? 'down' : 'right'} size={16} />
              </button>
            : <span data-live={live}>{status.words}</span>}
        </div>
        {steps && show && history && <Steps id={activityId} open={open} m={m} live={live} from={from} history={history} last={last} without={live ? null : actions.without}
          summary={<RepositoryWork key={m.id} records={records} live={live} busy={busy} />}
          previousCount={previous.reduce((total, p) => total + p.history.count, 0)}
          previous={previous.map(({ part, history }) => <EarlierSteps key={part.m.id} part={part} history={history} busy={busy} current={m} />)} />}
      </ThoughtClock>
      {earlier.map(({ m: prior, marker }, i) => <Fragment key={prior.id}>
        {before(prior)}
        <EarlierContent m={prior} busy={busy} current={m} filesWarning={warnings[i]!} />
        {after(prior, marker)}
        {before(marker)}
        {marker.told.length > 0 && <Question m={marker} busy={busy} />}
        {after(marker, earlier[i + 1]?.m ?? m)}
      </Fragment>)}
      {before(m)}
      <AnswerContent key={m.id} actions={actions} live={live} last={last} filesWarning={warnings.at(-1)!} moves={!['ask', 'wait'].includes(status.mood)} />
      {!live && <AnswerFooter {...actions} />}
    </article>
  )
}
