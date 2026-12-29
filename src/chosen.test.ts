import { expect, test, vi } from 'vitest'
import { nearestEffort, scale } from './chosen'
import type { Effort, Model } from './types'

vi.mock('./host', () => ({ call: vi.fn(), asProblem: (e: unknown) => e }))

const model = (has: string, place: Model['place'] = 'local') => ({ place, efforts: has ? has.split(' ') : [] }) as unknown as Model
const open = (m: Model) => scale(m).filter((s) => !s.missing).map((s) => s.effort).join(' ')
const missing = (m: Model) => scale(m).filter((s) => s.missing).map((s) => s.effort).join(' ')

// the same as in core/src/models/mod.rs: the screen shows what is really asked for
test('a missing effort becomes the closest one', () => {
  for (const [has, wanted, gets] of [
    ['off low high xhigh', 'medium', 'high'],
    ['off low high xhigh', 'on', 'high'],
    ['off low medium high', 'xhigh', 'high'],
    ['off low medium high', 'on', 'medium'],
    ['off high', 'low', 'high'],
    ['low medium high xhigh', 'off', 'low'],
    ['off on', 'xhigh', 'on'],
  ] as [string, Effort, Effort][]) expect(nearestEffort(model(has), wanted), `${wanted} of ${has}`).toBe(gets)
})

test('levels a model lacks are shown, and can not be chosen', () => {
  const qwen = model('off low high xhigh')
  expect([open(qwen), missing(qwen)]).toEqual(['off low high xhigh max', 'medium'])
  const gemma = model('off on')
  expect([open(gemma), missing(gemma)]).toEqual(['off on max', 'low medium high xhigh'])
  expect(open(model(''))).toBe('off max')
  const online = scale(model('low medium high', 'cloud'))
  expect(online.filter((s) => s.missing)).toEqual([{ effort: 'off', missing: 'model' }, { effort: 'xhigh', missing: 'model' }, { effort: 'max', missing: 'cloud' }])
})
