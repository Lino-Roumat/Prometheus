import { useId, useState } from 'react'
import { useApp } from '../store'
import { text } from '../text'
import type { Usage } from '../types'
import { useAway } from '../ui/parts'
import { contextUsed, latestUsage } from './contextUsage'
import { useUsageTip } from './useUsageTip'

/** One saved measurement, without recounting text or looking at unsent words. */
export function ContextRing({ chatId, model }: { chatId?: string; model?: string }) {
  const usage = useApp(s => latestUsage(s.open, chatId, model))
  return usage && <Ring usage={usage} />
}

export const Circle = ({ share }: { share: number }) => (
  <svg viewBox="0 0 20 20" width="18" height="18" fill="none" strokeWidth="2.5" aria-hidden="true">
    <circle cx="10" cy="10" r="7" stroke="var(--line2)" />
    <circle cx="10" cy="10" r="7" stroke="currentColor" transform="rotate(-90 10 10)" pathLength="100"
      strokeDasharray={`${Math.min(1, share) * 100} 100`} />
  </svg>
)

function Ring({ usage }: { usage: Usage }) {
  const value = contextUsed(usage)!
  const [shown, show] = useState(false)
  const id = useId()
  const wrap = useAway(shown, () => show(false))
  const tip = useUsageTip(shown, true)
  return (
    <div className="context-ring" ref={wrap}
      onPointerEnter={e => e.pointerType !== 'touch' && show(true)}
      onPointerLeave={e => e.pointerType !== 'touch' && !wrap.current?.contains(document.activeElement) && show(false)}>
      <button type="button" className="icon-button" aria-label={text.usage.context} aria-describedby={shown ? id : undefined}
        onFocus={() => show(true)} onBlur={() => show(false)} onClick={() => show(true)} data-full={value.full}>
        <Circle share={value.share} />
      </button>
      {shown && <div ref={tip} id={id} role="tooltip" className="usage-card context-tip">
        {text.usage.contextSummary(value.used, value.limit, Math.round(value.share * 100))}
        {value.full && <small>{text.usage.nearlyFull}</small>}
      </div>}
    </div>
  )
}
