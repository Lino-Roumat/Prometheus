import { useState } from 'react'
import { text } from '../text'
import { Icon } from '../ui/Icon'
import { wordsOf, type Point } from './points'
import './plan.css'

const t = text.plan
const ICONS = { works: 'check', broken: 'close', unclear: 'question' } as const

function Row({ p }: { p: Point }) {
  const [open, setOpen] = useState(false)
  const is = p.is ?? 'open'
  const inside = <>
    {p.is ? <Icon name={ICONS[p.is]} /> : <i />}
    <span>{wordsOf(p)}<span className="unseen"> ({t.is[is]})</span></span>
  </>
  if (!p.is || (p.is === 'works' && !p.saw.length)) return <li data-is={is}><div className="point">{inside}</div></li>
  return (
    <li data-is={is}>
      <button type="button" className="point" aria-expanded={open} onClick={() => setOpen(!open)}>{inside}<Icon name={open ? 'down' : 'right'} size={16} /></button>
      {open && (
        <div className="point-more">
          {p.saw.map((s, n) => <p key={n}>{s.what && <b>{s.what}. </b>}{s.is === 'unclear' ? null : s.before || s.after ? t.measured(s.before, s.after) : t.stuck}</p>)}
          {p.is === 'unclear' && <p>{t.unclearMore}</p>}
          {p.why && <p>{t.why(p.why)}</p>}
        </div>
      )}
    </li>
  )
}

export const List = ({ points }: { points: Point[] }) => <ol className="points">{points.map((p) => <Row key={p.text} p={p} />)}</ol>
