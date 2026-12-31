import { useId, useState } from 'react'
import { onPhone } from '../phone/on'
import { useApp } from '../store'
import type { Message } from '../types'
import { contextUsed } from './contextUsage'
import { useUsageTip } from './useUsageTip'
import { chatPrice, credits } from './prices'
import { text } from '../text'

const t = text.usage

/** One bar, filled in parts from the left: each is a share of the whole. */
const Bar = ({ parts }: { parts: number[] }) => (
  <div className="usage-bar" aria-hidden>{parts.map((part, i) => <i key={i} style={{ width: `${Math.min(100, part * 100).toFixed(1)}%` }} />)}</div>
)

/** What an answer took: its speed under the answer, the rest when the person points at it, or taps it on a phone. */
export function UsageCard({ m }: { m: Message }) {
  const [shown, show] = useState(false)
  const cost = useApp(s => shown && m.place === 'cloud' && s.open ? chatPrice(s.open.messages) : null)
  const id = useId()
  const card = useUsageTip(shown)
  const model = useApp(s => s.sources?.find(x => x.models.some(item => item.key === m.model))?.models.find(item => item.key === m.model))
  const alias = useApp(s => m.model && s.settings.aliases?.[m.model])
  // older answers and stopped ones were not measured, and a guess would look like a fact
  if (!m.usage) return null
  const { input, output, speed, inputGuessed, outputGuessed } = m.usage
  const context = contextUsed(m.usage)
  const either = inputGuessed || outputGuessed
  const total = input + output
  const rate = speed == null ? null : (outputGuessed ? '≈' : '') + speed.toFixed(1)
  return (
    <div className="speed" onMouseMove={() => show(true)} onMouseLeave={() => !onPhone && show(false)}
      onFocus={() => show(true)} onBlur={() => show(false)} onKeyDown={e => e.key === 'Escape' && show(false)}>
      <button type="button" className="quiet" aria-describedby={shown ? id : undefined} onClick={() => show(true)}>
        {rate ? t.speed(rate) : t.title}
      </button>
      {shown && <div ref={card} id={id} role="tooltip" className="usage-card">
        <b>{alias || m.modelName}</b>
        <small>{[model?.sourceName, m.place && text.place[m.place], model?.id ?? (alias && m.modelName)].filter(Boolean).join(' · ')}</small>
        {rate && <div className="usage-rate"><b>{rate}</b><span>{t.perSecond}</span></div>}
        {context && <div className="usage-row">
          <div><span>{t.context}</span><b>{t.of(context.used, context.limit)}</b></div>
          <Bar parts={[context.share]} />
          <small>{context.full ? t.full : t.room}</small>
        </div>}
        {total > 0 && <div className="usage-row">
          <div><span>{t.used}</span><b>{t.amount(total, either)}</b></div>
          <Bar parts={[input / total, output / total]} />
          <small>{t.usedAbout(t.amount(input, inputGuessed), t.amount(output, outputGuessed))}</small>
        </div>}
        {either && <small>{t.estimated}</small>}
        {m.place === 'cloud' && <>
          <div className="usage-time"><span>{t.answerCost}</span><b>{credits(m.state === 'done' ? m.usage.creditNanos : null)}</b></div>
          <div className="usage-time"><span>{t.chatCost}</span><b>{cost}</b></div>
        </>}
        {m.totalMs != null && <div className="usage-time"><span>{t.worked}</span><b>{t.seconds(m.totalMs)}</b></div>}
        {m.thinkingMs != null && <div className="usage-time"><span>{t.thought}</span><b>{t.seconds(m.thinkingMs)}</b></div>}
      </div>}
    </div>
  )
}
