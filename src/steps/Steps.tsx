import { useEffect, useId, useLayoutEffect, useRef, useState, type ReactNode } from 'react'
import { Chosen, startsSkill, WithoutIt, type Without } from '../skills/Used'
import { text } from '../text'
import type { Message, Step } from '../types'
import { Icon, type IconName } from '../ui/Icon'
import { iconOf, value } from './field'
import { kindOf } from './kinds'
import { isPass } from './max'
import { askedIn, ASK } from '../cards/shapes'
import { Answered } from '../cards/QuestionCard'
import type { Thought } from './say'
import { ended, type historyOf } from './history'
import { Plan } from '../plan/Plan'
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

function Group({ steps, wrote, side }: { steps: Step[]; wrote?: Thought[]; side?: ReactNode }) {
  const s = steps.at(-1)!
  const kind = kindOf(s)
  // what did not work says so in front already
  const icon = s.state === 'done' || !ended(s) ? iconOf(kind, s) : 'close'
  const doing = (kind.doing ?? kind.now)(s)
  const words = s.state === 'running' ? doing : s.state === 'stopped' ? `${doing}, ${t.stopped}` : steps.length > 1 ? kind.together!(steps) : kind.line(s)
  const inside = steps.length > 1 ? steps.map((one) => <Group key={one.id} steps={[one]} />) : kind.more?.(s)
  const card = s.tool === ASK ? askedIn(s) : null
  const more = card?.answers.length ? <Answered {...card} /> : wrote ? <>{inside}<Past list={wrote} /></> : inside
  const reused = steps.filter((one) => value(one, 'reused') === true).length
  return <Row icon={icon} now={!ended(s)} words={reused ? <>{words} · {t.reused(reused)}</> : words} more={more} side={side} />
}

/** What the model thought. While it thinks, the newest words stay in view, until the person scrolls up to read. */
export function Thoughts({ words, now }: { words: string; now: boolean }) {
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

/** Both labels use the same start, even if a chat is closed and opened mid-thought. */
export function ThinkingTime({ since }: { since: number }) {
  const [now, setNow] = useState(Date.now)
  useEffect(() => {
    const tick = setInterval(() => setNow(Date.now()), 1000)
    return () => clearInterval(tick)
  }, [])
  return t.thinking(now - since)
}

function Past({ list }: { list: Thought[] }) {
  return list.map(({ from, words, ms }) => (
    <Row key={from} icon="bulb" words={t.thought(ms)} more={<Thoughts words={words} now={false} />} />
  ))
}

interface Work {
  m: Message
  live: boolean
  from: number | null
  since: number
  history: ReturnType<typeof historyOf>
  all: boolean
  toggle: () => void
  last: boolean
  without: Without
}

/** While working, keep just the current activity and one disclosure for the history. */
export function Steps({ m, live, from, since, history: { parts, count }, all, toggle, last, without }: Work) {
  const history = useId()
  const compact = live && from === null
  const planId = planOf(m)?.id
  const side = (s: Step) => {
    const skill = startsSkill(m, s)
    return skill && <WithoutIt name={skill} without={without} />
  }
  return (
    <div className="steps">
      {compact && count > 0 && <button type="button" className="step" aria-expanded={all} aria-controls={history} onClick={toggle}>
        <Icon name="history" /><span>{t.done(count)}</span><Icon name={all ? 'down' : 'right'} size={16} />
      </button>}
      <div id={history} hidden={compact && !all}>
        <Chosen m={m} without={without} />
        {parts.map((p) => (
          <div key={p.at}>
            {p.thought && <Past list={p.thought} />}
            {p.said && <p className="said">{p.said}</p>}
            {p.steps.some((s) => value(s, 'copied')) && <Row icon="history" words={text.agent.steps.copied} more={null} />}
            {p.steps[0]?.tool === PLAN && p.steps[0].state === 'done' && pointsOf(p.steps[0]).length
              ? <Plan step={p.steps[0]} live={live} last={last && p.steps[0].id === planId} />
              : p.steps.length > 0 && <Group steps={p.steps} wrote={p.wrote} side={side(p.steps[0]!)} />}
          </div>
        ))}
      </div>
      {live && m.steps.filter(s => !ended(s) && (kindOf(s).doing || (from !== null && isPass(s)))).map(s => <Group key={s.id} steps={[s]} />)}
      {from !== null && <Row key={from} icon="bulb" now words={<ThinkingTime since={since} />} more={<Thoughts words={m.thinking.slice(from)} now />} />}
    </div>
  )
}
