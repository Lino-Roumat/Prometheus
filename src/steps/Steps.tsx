import { useLayoutEffect, useRef, useState, type ReactNode } from 'react'
import { asItIsNow, onlyTicks } from '../agent/ToDo'
import { Chosen, startsSkill, WithoutIt, type Without } from '../skills/Used'
import { text } from '../text'
import type { Message, Step } from '../types'
import { Icon, type IconName } from '../ui/Icon'
import { iconOf, value } from './field'
import { kindOf } from './kinds'
import { isPass } from './max'
import { thoughtsIn, told } from './say'
import './steps.css'

const t = text.steps
/** While it works, only the latest are shown, so the words beside Nano stay in view. */
const LATEST = 8

const ended = (s: Step) => s.state !== 'running'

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

function Group({ steps, wrote, side }: { steps: Step[]; wrote?: string; side?: ReactNode }) {
  const s = steps.at(-1)!
  const kind = kindOf(s)
  // what did not work says so in front already
  const icon = s.state === 'done' || !ended(s) ? iconOf(kind, s) : 'close'
  const doing = (kind.doing ?? kind.now)(s)
  const words = s.state === 'running' ? doing : s.state === 'stopped' ? `${doing}, ${t.stopped}` : steps.length > 1 ? kind.together!(steps) : kind.line(s)
  const inside = steps.length > 1 ? steps.map((one) => <Group key={one.id} steps={[one]} />) : kind.more?.(s)
  const more = wrote ? <>{inside}<Thoughts words={wrote} now={false} /></> : inside
  const reused = steps.filter((one) => value(one, 'reused') === true).length
  return <Row icon={icon} now={!ended(s)} words={reused ? <>{words} · {t.reused(reused)}</> : words} more={more} side={side} />
}

interface Part {
  /** The place of its first step. What was thought after the last step has the place of the next one. */
  at: number
  thought?: string
  said?: string
  steps: Step[]
  /** What was thought and written in a pass of Max that is over. There are many, so each opens under its line. */
  wrote?: string
}

/** Everything in the order it happened. Steps of the same kind that follow each other are one, as long as there were no words between them. */
function partsOf(m: Message): Part[] {
  const said = told(m).before
  const thoughts = thoughtsIn(m)
  const out: Part[] = []
  /** Puts what was thought before this place where it belongs, and gives back what stands there on its own. */
  const alone = (at: number) => {
    const [thought, before] = [thoughts.get(at), m.steps[at - 1]]
    if (!thought || !isPass(before) || !ended(before!)) return thought
    out.at(-1)!.wrote = thought
  }
  asItIsNow(m.steps).forEach((s, at) => {
    const words = { thought: alone(at), said: said.get(at) }
    const quiet = !words.thought && !words.said
    // one that asks has a card of its own, and so has the list of steps
    const apart = s.state === 'waiting' || s.state === 'asking' || onlyTicks(s)
    const last = out.at(-1)?.steps
    const joins = quiet && last?.[0]?.tool === s.tool && kindOf(s).together && s.state === 'done' && last[0].state === 'done'
    if (apart && quiet) return
    if (joins) last.push(s)
    else out.push({ at, ...words, steps: apart ? [] : [s] })
  })
  const thought = alone(m.steps.length)
  if (thought) out.push({ at: m.steps.length, thought, steps: [] })
  return out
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

/** What the model thought and did before and between its words. Shown while it works, one click away afterwards. */
export function Steps({ m, live, thinking, without }: { m: Message; live: boolean; thinking: boolean; without: Without }) {
  const [all, setAll] = useState(false)
  const parts = partsOf(m)
  const side = (s: Step) => {
    const skill = startsSkill(m, s)
    return skill && <WithoutIt name={skill} without={without} />
  }
  const hidden = live && !all ? Math.max(0, parts.length - LATEST) : 0
  return (
    <div className="steps">
      <Chosen m={m} without={without} />
      {hidden > 0 && <button type="button" className="step" onClick={() => setAll(true)}><i /><span>{t.earlier(hidden)}</span></button>}
      {parts.slice(hidden).map((p) => (
        <div key={p.at}>
          {p.thought && <Thoughts words={p.thought} now={thinking && p.at === m.steps.length} />}
          {p.said && <p className="said">{p.said}</p>}
          {p.steps.some((s) => value(s, 'copied')) && <Row icon="history" words={text.agent.steps.copied} more={null} />}
          {p.steps.length > 0 && <Group steps={p.steps} wrote={p.wrote} side={side(p.steps[0]!)} />}
        </div>
      ))}
    </div>
  )
}
