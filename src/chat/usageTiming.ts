import { text } from '../text'

/** Older answers, or providers lacking a measurement, have no value for it. */
export interface UsageTiming {
  preparationMs?: number | null
  providerPrepareMs?: number | null
  firstOutputMs?: number | null
  promptMs?: number | null
  generationMs?: number | null
  loadMs?: number | null
  evaluatedTokens?: number | null
  cachedTokens?: number | null
  rounds: number
}

const t = text.usage.timing

export function timingRows(timing?: UsageTiming | null) {
  if (!timing) return []
  const rows: { label: string; value: string }[] = []
  const add = (label: string, n: number | null | undefined, format = t.duration) => {
    if (n != null && Number.isSafeInteger(n) && n >= 0) rows.push({ label, value: format(n) })
  }
  add(t.prepare, timing.preparationMs)
  add(t.provider, timing.providerPrepareMs)
  add(t.first, timing.firstOutputMs)
  add(t.prefill, timing.promptMs)
  add(t.generating, timing.generationMs)
  add(t.loading, timing.loadMs)
  const amount = (n: number) => text.usage.amount(n, false)
  add(t.evaluated, timing.evaluatedTokens, amount)
  add(t.cached, timing.cachedTokens, amount)
  return rows
}
