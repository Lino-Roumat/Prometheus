import { useEffect, useMemo, useRef, useState, type KeyboardEvent, type PointerEvent } from 'react'
import { draw } from '../../libraries/sprites'
import { colourOf } from '../../libraries/sprites/colours'
import { walk } from '../../libraries/sprites/walk'
import { text } from '../text'
import type { Drawing } from './pixels'

const t = text.sprites
/** How long each picture of a walk is shown. */
const STEP = 180

const urlOf = (d: Drawing, rows = d.rows) => draw(d, rows, colourOf(d.colour)).toDataURL()

/** One sprite, as large as its box. */
export function Face({ drawing }: { drawing: Drawing }) {
  const url = useMemo(() => urlOf(drawing), [drawing])
  return <img className="sprite" src={url} alt="" draggable={false} />
}

const still = () => document.documentElement.dataset.still === 'true' || matchMedia('(prefers-reduced-motion: reduce)').matches

/** The same one walking, so the person sees at once what a pixel does to it. */
export function Walking({ drawing }: { drawing: Drawing }) {
  const urls = useMemo(() => walk(drawing.rows).map((rows) => urlOf(drawing, rows)), [drawing])
  const [step, setStep] = useState(0)
  useEffect(() => {
    if (still()) return
    const timer = setInterval(() => setStep((s) => (s + 1) % 4), STEP)
    return () => clearInterval(timer)
  }, [])
  return <img className="sprite" src={urls[step]} alt={t.walking} draggable={false} />
}

type Spot = [x: number, y: number]
interface Props {
  drawing: Drawing
  /** From one place to the next. `first` when the pen was just put down. */
  onDraw: (from: Spot, to: Spot, first: boolean) => void
}

/** Where it is drawn: with a mouse, a finger or a pen, and with the keys. */
export function Pixels({ drawing, onDraw }: Props) {
  const box = useRef<HTMLDivElement>(null)
  const last = useRef<Spot | null>(null)
  const [here, setHere] = useState<Spot | null>(null)
  const [wide, high] = [drawing.rows[0]!.length, drawing.rows.length]
  const url = useMemo(() => urlOf(drawing), [drawing])

  const spotOf = (e: PointerEvent): Spot => {
    const r = box.current!.getBoundingClientRect()
    return [Math.floor(((e.clientX - r.left) / r.width) * wide), Math.floor(((e.clientY - r.top) / r.height) * high)]
  }
  const down = (e: PointerEvent) => {
    if (e.button) return
    e.currentTarget.setPointerCapture(e.pointerId)
    const spot = spotOf(e)
    last.current = spot
    setHere(null)
    onDraw(spot, spot, true)
  }
  const move = (e: PointerEvent) => {
    const from = last.current
    if (!from) return
    const to = spotOf(e)
    if (to[0] === from[0] && to[1] === from[1]) return
    last.current = to
    onDraw(from, to, false)
  }
  const up = () => { last.current = null }
  const key = (e: KeyboardEvent) => {
    const [x, y] = here ?? [Math.floor(wide / 2), Math.floor(high / 2)]
    const to = ({ ArrowLeft: [x - 1, y], ArrowRight: [x + 1, y], ArrowUp: [x, y - 1], ArrowDown: [x, y + 1], ' ': [x, y] } as Record<string, Spot>)[e.key]
    if (!to) return
    e.preventDefault()
    if (e.key === ' ') onDraw(to, to, true)
    setHere([Math.max(0, Math.min(wide - 1, to[0])), Math.max(0, Math.min(high - 1, to[1]))])
  }
  return (
    <div
      ref={box} className="pixels" role="application" aria-label={t.grid(wide, high)} tabIndex={0}
      style={{ aspectRatio: `${wide} / ${high}`, backgroundSize: `${100 / wide}% ${100 / high}%` }}
      onPointerDown={down} onPointerMove={move} onPointerUp={up} onPointerCancel={up} onKeyDown={key} onBlur={() => setHere(null)}
    >
      <img className="sprite" src={url} alt="" draggable={false} />
      {here && <i style={{ left: `${(here[0] / wide) * 100}%`, top: `${(here[1] / high) * 100}%`, width: `${100 / wide}%`, height: `${100 / high}%` }} />}
    </div>
  )
}
