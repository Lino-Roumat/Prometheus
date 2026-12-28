import { useEffect, useState } from 'react'
import { call } from '../host'
import { attempt } from '../store'
import { text } from '../text'
import type { Step } from '../types'
import { value } from '../steps/field'
import './eyes.css'

const t = text.eyes

/** The pictures of a game that a step took, by their names. */
export function shotsOf(s: Step): string[] {
  const v = value(s, 'shots')
  return Array.isArray(v) ? v.filter((id) => typeof id === 'string') : []
}

function Shot({ id, n }: { id: string; n: number }) {
  const [src, setSrc] = useState<string | null>(null)
  const [large, setLarge] = useState(false)
  useEffect(() => {
    void attempt(call<string>('shot', { id })).then(setSrc)
  }, [id])
  // its place is there from the start, so nothing jumps when it comes
  return (
    <button type="button" className="shot" data-large={large} title={large ? t.smaller : t.larger} aria-expanded={large} onClick={() => setLarge(!large)}>
      {src && <img src={src} alt={t.shots[n] ?? t.shots.at(-1)} />}
    </button>
  )
}

/** What Prometheus saw while it played. */
export const Shots = ({ ids }: { ids: string[] }) => <div className="shots">{ids.map((id, n) => <Shot key={id} id={id} n={n} />)}</div>
