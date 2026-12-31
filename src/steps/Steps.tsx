import { createContext, useContext, useEffect, useId, useLayoutEffect, useRef, useState, type ReactNode } from 'react'
import { Chosen, startsSkill, WithoutIt, type Without } from '../skills/Used'
import { text } from '../text'
import type { Message, Step } from '../types'
import { Icon, type IconName } from '../ui/Icon'
import { iconOf, value } from './field'
import { kindOf } from './kinds'
import { askedIn, ASK } from '../cards/shapes'
import { Answered } from '../cards/QuestionCard'
import type { Thought } from './say'
import { ended, type historyOf } from './history'
import { Plan, type PlanEditor } from '../plan/Plan'
import { planOf, pointsOf, PLAN } from '../plan/points'
import './steps.css'

const t = text.steps

function Row({ icon, now = false, words, more, side }: { icon: IconName; now?: boolean; words: ReactNode; more: ReactNode; side?: ReactNode }) {
  const [open, setOpen] = useState(false)
  const inside = <><Icon name={icon} /><span>{words}</span></>
  if (!more) return <div className="step" data-now={now}>{inside}{side}</div>
  return (
    <>
      <button type="button" className="step" data-now={now} aria-expanded={open} onClick={() => setOpen(!open)}>
        {inside}
        <Icon name={open ? 'down' : 'right'} size={16} />
      </button>
      {side && <div className="step"><i />{side}</div>}
      {open && <div className="step-more">{more}</div>}
    </>
  )
}

function Group({ steps, wrote, side, details }: { steps: Step[]; wrote?: Thought[]; side?: ReactNode; details?: ReactNode }) {
  const s = steps.at(-1)!
  const kind = kindOf(s)
  // what did not work says so in front already
  const icon = s.state === 'done' || !ended(s) ? iconOf(kind, s) : 'close'
  const doing = (kind.doing ?? kind.now)(s)
  const words = s.state === 'running' ? doing : s.state === 'stopped' ? `${doing}, ${t.stopped}` : steps.length > 1 ? kind.together!(steps) : kind.line(s)
  const inside = steps.length > 1 ? steps.map((one) => <Group key={one.id} steps={[one]} />) : kind.more?.(s)
  const card = s.tool === ASK ? askedIn(s) : null
  const more = card?.answers.length ? <><Answered {...card} />{details}</> : wrote ? <>{inside}<Past list={wrote} /></> : inside
  const reused = steps.filter((one) => value(one, 'reused') === true).length
  return <Row icon={icon} now={!ended(s)} words={reused ? <>{words} · {t.reused(reused)}</> : words} more={more} side={side} />
}

/** What the model thought. While it thinks, the newest words stay in view, until the person scrolls up to read. */
function Thoughts({ words, now }: { words: string; now: boolean }) {
  const box = useRef<HTMLDivElement>(null)
  const follow = useRef(now)
  const before = useRef(0)
  useLayoutEffect(() => {
    if (follow.current) box.current!.scrollTop = box.current!.scrollHeight
  }, [words])
  const scrolled = () => {
    const b = box.current!
    if (b.scrollTop < before.current - 2) follow.current = false
    else if (now && b.scrollHeight - b.scrollTop - b.clientHeight < 20) follow.current = true
    before.current = b.scrollTop
  }
  return <div ref={box} className="thoughts" role="group" aria-label={text.chat.thoughts} onScroll={scrolled}>{words}</div>
}

const Clock = createContext('')

/** Keep the header and its nested row on the exact same tick, without ticking the rest of the answer. */
export function ThoughtClock({ since, children }: { since: number; children: ReactNode }) {
  const [now, setNow] = useState(() => since ? Date.now() : 0)
  useEffect(() => {
    if (!since) return
    const tick = () => setNow(Date.now())
    tick()
    const timer = setInterval(tick, 1000)
    return () => clearInterval(timer)
  }, [since])
  return <Clock.Provider value={since ? t.thinking(now - since) : ''}>{children}</Clock.Provider>
}

export const ThinkingTime = () => useContext(Clock)

function Past({ list }: { list: Thought[] }) {
  return list.map(({ from, words, ms }) => (
    <Row key={from} icon="bulb" words={t.thought(ms)} more={<Thoughts words={words} now={false} />} />
  ))
}

interface Work {
  id: string
  open: boolean
  m: Message
  live: boolean
  from: number | null
  history: ReturnType<typeof historyOf>
  all: boolean
  toggle: () => void
  edit: PlanEditor | null
  without: Without
}

type Rows = Pick<Work, 'm' | 'live' | 'edit' | 'without'> & {
  parts: Work['history']['parts']
  question?: string
  details?: ReactNode
}

/** Render a segment with the offsets, skills, plans and actions of its own saved answer. */
export function StepRows({ m, live, edit, without, parts, question, details }: Rows) {
  const planId = planOf(m)?.id
  const side = (s: Step) => {
    const skill = startsSkill(m, s)
    return skill && <WithoutIt name={skill} without={without} />
  }
  return <>
    <Chosen m={m} without={without} />
    {parts.map((p) => {
      const s = p.steps[0]
      const points = s?.tool === PLAN && s.state === 'done' ? pointsOf(s) : []
      return <div key={p.at}>
        {p.thought && <Past list={p.thought} />}
        {p.said && <p className="said">{p.said}</p>}
        {p.steps.some((s) => value(s, 'copied')) && <Row icon="history" words={text.agent.steps.copied} more={null} />}
        {s && (points.length ? <Plan step={s} points={points} live={live} edit={s.id === planId ? edit : null} />
          : <Group steps={p.steps} wrote={p.wrote} side={side(s)} details={s.id === question ? details : undefined} />)}
      </div>
    })}
  </>
}

/** While working, keep just the current activity and one disclosure for the history. */
export function Steps({ id, open, m, live, from, history: { parts, count, running }, all, toggle, edit, without, previous, previousCount = 0 }: Work & { previous?: ReactNode; previousCount?: number }) {
  const history = useId()
  const compact = live && from === null
  const total = count + previousCount
  return (
    <div className="steps" id={id}>
      {compact && total > 0 && <button type="button" className="step" aria-expanded={all} aria-controls={history} onClick={toggle}>
        <Icon name="history" /><span>{t.done(total)}</span><Icon name={all ? 'down' : 'right'} size={16} />
      </button>}
      <div id={history} hidden={from !== null ? !open : compact && !all}>
        {previous}
        <StepRows key={m.id} m={m} live={live} edit={edit} without={without} parts={parts} />
      </div>
      {live && running.map(s => <Group key={s.id} steps={[s]} />)}
      {from !== null && open && (total === 0 ? <Thoughts words={m.thinking.slice(from)} now />
        : <Row key={m.id + from} icon="bulb" now words={<ThinkingTime />} more={<Thoughts words={m.thinking.slice(from)} now />} />)}
    </div>
  )
}
