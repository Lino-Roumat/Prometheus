import { useId, useState } from 'react'
import { useApp } from '../store'
import { text } from '../text'
import type { Message } from '../types'
import { useAway } from '../ui/parts'
import { contextUsed, latestMeasuredAnswer } from './contextUsage'
import { UsageCard } from './UsageCard'
import { useUsageTip } from './useUsageTip'

/** One saved measurement, without recounting text or looking at unsent words. */
export function ContextRing({ chatId, model }: { chatId?: string; model?: string }) {
  const m = useApp(s => latestMeasuredAnswer(s.open, chatId, model))
  return m && <Ring key={chatId} m={m} />
}

export const Circle = ({ share }: { share: number }) => (
  <svg viewBox="0 0 20 20" width="18" height="18" fill="none" strokeWidth="2.5" aria-hidden="true">
    <circle cx="10" cy="10" r="7" stroke="var(--line2)" />
    <circle cx="10" cy="10" r="7" stroke="currentColor" transform="rotate(-90 10 10)" pathLength="100"
      strokeDasharray={`${Math.min(1, share) * 100} 100`} />
  </svg>
)

function Ring({ m }: { m: Message }) {
  const value = contextUsed(m.usage)!
  const [shown, show] = useState(false)
  const id = useId()
  const wrap = useAway(shown, () => show(false))
  const tip = useUsageTip(shown, show)
  return (
    <div className="context-ring" ref={wrap}
      onPointerEnter={e => e.pointerType !== 'touch' && show(true)}
      onBlur={e => !e.currentTarget.contains(e.relatedTarget) && show(false)}>
      <button type="button" className="icon-button" aria-label={text.usage.context} aria-describedby={shown ? id : undefined}
        onFocus={() => show(true)} onClick={() => show(true)} data-full={value.full}
        onKeyDown={e => {
          const card = tip.current
          if (!card || card.scrollHeight <= card.clientHeight) return
          const distances: Record<string, number> = { ArrowDown: 40, ArrowUp: -40, PageDown: card.clientHeight,
            PageUp: -card.clientHeight, End: card.scrollHeight, Home: -card.scrollHeight }
          const by = distances[e.key]
          if (by !== undefined) { e.preventDefault(); card.scrollBy(0, by) }
        }}>
        <Circle share={value.share} />
      </button>
      {shown && <div ref={tip} id={id} role="tooltip" className="usage-card">
        <UsageCard m={m} />
      </div>}
    </div>
  )
}
