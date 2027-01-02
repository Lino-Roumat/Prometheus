import { expect, test } from 'vitest'
import { timingRows } from './usageTiming'

test('shows actual provider metrics and distinguishes an observed zero from a missing value', () => {
  expect(timingRows({ rounds: 2, preparationMs: 120, providerPrepareMs: 0, firstOutputMs: 4510, promptMs: 4100,
    generationMs: 2000, evaluatedTokens: 3290, cachedTokens: 0 })).toEqual([
    { label: 'Context & tool setup', value: '120 ms' },
    { label: 'Model app setup', value: '0 ms' },
    { label: 'Request to first output', value: '4.5 s' },
    { label: 'Prompt processing', value: '4.1 s' },
    { label: 'Model generation', value: '2.0 s' },
    { label: 'Prompt tokens processed', value: '3,290' },
    { label: 'Prompt tokens cached', value: '0' },
  ])
})

test('old answers and unknown or invalid provider measurements never show guessed numbers', () => {
  expect(timingRows()).toEqual([])
  expect(timingRows({ rounds: 1, promptMs: null, cachedTokens: -1, generationMs: NaN, evaluatedTokens: 2.5 })).toEqual([])
  expect(timingRows({ rounds: 1, firstOutputMs: 0 })).toEqual([{ label: 'Request to first output', value: '0 ms' }])
})
