import { useApp } from '../store'
import type { Message, Usage } from '../types'
import { contextUsed } from './contextUsage'
import { chatPrice, credits } from './prices'
import { text } from '../text'
import { timingRows, type UsageTiming } from './usageTiming'

const t = text.usage

/** One bar, filled in parts from the left: each is a share of the whole. */
const Bar = ({ parts }: { parts: number[] }) => (
  <div className="usage-bar" aria-hidden>{parts.map((part, i) => <i key={i} style={{ width: `${Math.min(100, part * 100).toFixed(1)}%` }} />)}</div>
)

const rateOf = (usage: Usage | null) => usage?.speed == null ? null : (usage.outputGuessed ? '≈' : '') + usage.speed.toFixed(1)

/** Under each answer the recorded writing speed is just text, not another control. */
export function AnswerSpeed({ usage }: { usage: Usage | null }) {
  const rate = rateOf(usage)
  return rate && <span className="speed">{t.speed(rate)}</span>
}

/** Mounted only while the composer ring is open, for its exact saved answer. */
export function UsageCard({ m }: { m: Message }) {
  const cost = useApp(s => m.place === 'cloud' && s.open ? chatPrice(s.open.messages) : null)
  const model = useApp(s => s.sources?.find(x => x.models.some(item => item.key === m.model))?.models.find(item => item.key === m.model))
  const alias = useApp(s => m.model && s.settings.aliases?.[m.model])
  // older answers and stopped ones were not measured, and a guess would look like a fact
  if (!m.usage) return null
  const { input, output, inputGuessed, outputGuessed } = m.usage
  const context = contextUsed(m.usage)
  const either = inputGuessed || outputGuessed
  const total = input + output
  const rate = rateOf(m.usage)
  return (
    <>
      <b>{alias || m.modelName}</b>
      <small>{[model?.sourceName, m.place && text.place[m.place], model?.id ?? (alias && m.modelName)].filter(Boolean).join(' · ')}</small>
      {rate && <div className="usage-rate"><b>{rate}</b><span>{t.perSecond}</span></div>}
      {context && <div className="usage-row">
        <div><span>{t.context}</span><b>{t.of(context.used, context.limit, Math.round(context.share * 100))}</b></div>
        <Bar parts={[context.share]} />
        <small>{context.full ? t.nearlyFull : t.room}</small>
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
      <TimingDetails timing={m.usage.timing} />
      <small>{t.latest}</small>
    </>
  )
}

/** The measured stages, also used in the illustrated update tour. */
export function TimingDetails({ timing }: { timing?: UsageTiming | null }) {
  const rows = timingRows(timing)
  if (!timing || !rows.length) return null
  return <>
    <div className="usage-row"><b>{t.timing.title}</b></div>
    {rows.map(row => <div key={row.label} className="usage-time"><span>{row.label}</span><b>{row.value}</b></div>)}
    <small>{t.timing.rounds(timing.rounds)} {t.timing.overlap}</small>
  </>
}
