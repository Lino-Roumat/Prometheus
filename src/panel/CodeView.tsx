import { useEffect, useLayoutEffect, useMemo, useRef, useState } from 'react'
import { paint } from '../chat/CodeBox'

interface Lines {
  from: number
  to: number
}
interface Shown {
  code: string
  /** The lines a model changes right now. */
  at?: Lines | null
}

/** Colouring a long file takes a moment, so while it grows it is not done for every word. */
function useSteady(now: Shown, live: boolean): Shown {
  const [shown, setShown] = useState<Shown | null>(null)
  const newest = useRef(now)
  newest.current = now
  const timer = useRef(0)
  useEffect(() => {
    if (!live) return setShown(null)
    timer.current ||= window.setTimeout(() => {
      timer.current = 0
      setShown(newest.current)
    }, Math.min(400, now.code.length / 100))
  }, [now.code, now.at?.from, now.at?.to, live])
  useEffect(() => () => { clearTimeout(timer.current); timer.current = 0 }, [])
  return (live && shown) || now
}

export function CodeView({ code, at, language, file, live }: Shown & { language: string; file?: string; live: boolean }) {
  const box = useRef<HTMLDivElement>(null)
  const count = useRef<HTMLPreElement>(null)
  const follow = useRef(true)
  /** Where it went by itself, which is not the person scrolling. */
  const went = useRef(0)
  const shown = useSteady({ code, at }, live)
  const coloured = useMemo(() => paint(shown.code, language, file), [shown.code, language, file])
  const lines = useMemo(() => shown.code.split('\n').length, [shown.code])
  const numbers = useMemo(() => Array.from({ length: lines }, (_, n) => n + 1).join('\n'), [lines])
  useEffect(() => { if (live) follow.current = true }, [live])
  useLayoutEffect(() => {
    if (!live || !follow.current) return
    const b = box.current!
    const high = count.current!.offsetHeight / lines
    b.scrollTop = shown.at ? count.current!.offsetTop + shown.at.to * high - b.clientHeight * 0.7 : b.scrollHeight
    went.current = b.scrollTop
  }, [shown, live])
  const scrolled = () => {
    const b = box.current!
    follow.current = Math.abs(b.scrollTop - went.current) < 2 || (!at && b.scrollHeight - b.scrollTop - b.clientHeight < 40)
  }
  return (
    <div className="panel-code" ref={box} onScroll={scrolled} tabIndex={0}>
      {shown.at && <i className="new-lines" aria-hidden style={{ top: `calc(18px + ${shown.at.from * 1.7}em)`, height: `${(shown.at.to - shown.at.from) * 1.7}em` }} />}
      <pre aria-hidden ref={count}>{numbers}</pre>
      <pre><code>{coloured}</code></pre>
    </div>
  )
}
