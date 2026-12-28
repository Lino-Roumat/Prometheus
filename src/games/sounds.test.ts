import { beforeAll, expect, test, vi } from 'vitest'
import { played, type Tune } from '../../libraries/sounds/notes'
import { GROUPS, isTune, SOUNDS } from '../../libraries/sounds/set'
import { TUNES } from '../../libraries/sounds/tunes'
import { RATE, wave } from '../../libraries/sounds/zzfx'

// it listens for the first click, and there is no window here
let lib: typeof import('../../libraries/sounds')
let shape: typeof import('./shape')
beforeAll(async () => {
  vi.stubGlobal('addEventListener', () => {})
  vi.stubGlobal('document', { addEventListener: () => {} })
  lib = await import('../../libraries/sounds')
  shape = await import('./shape')
})
const loudest = (w: Float32Array) => w.reduce((most, n) => Math.max(most, Math.abs(n)), 0)

test('every ready sound can be heard, is short and ends in silence', () => {
  expect(Object.values(GROUPS).flatMap((g) => Object.keys(g))).toHaveLength(SOUNDS.size)
  expect(SOUNDS.size).toBe(37)
  for (const [name, sound] of SOUNDS) {
    const all = lib.waveOf(sound)
    expect(all.every(Number.isFinite), name).toBe(true)
    expect(loudest(all), name).toBeGreaterThan(0.04)
    expect(loudest(all), name).toBeLessThan(3)
    expect(all.length / RATE, name).toBeLessThan(2.6)
    expect(Math.abs(all.at(-1)!), name).toBeLessThan(0.02)
  }
})

test('every tune goes round without a gap, and all its parts are of the same length', () => {
  expect([...TUNES.keys()]).toEqual(['dungeon', 'adventure', 'boss', 'village', 'mystery', 'happy'])
  for (const [name, tune] of TUNES) {
    const parts = [tune.lead, tune.second, tune.bass].filter((p) => p).map((p) => p!.trim().split(/\s+/).length)
    expect(new Set(parts).size, name).toBe(1)
    const all = played(tune, true)
    expect(all.length / RATE, name).toBeGreaterThan(8)
    expect(loudest(all), name).toBeGreaterThan(0.1)
  }
})

test('names are understood the way models write them', () => {
  const named = (said: string) => { const s = lib.meant(said)?.sound; return [...SOUNDS].find(([, v]) => v === s)?.[0] }
  expect(['Coin', 'coin_pickup', 'enemyHit', 'laser low', 'lasers', 'game over', 'constructor', ''].map(named)).toEqual(['coin', 'coin', 'hit', 'laser', 'laser', 'lose', undefined, undefined])
  expect(lib.meant('laser low')!.way.higher).toBeLessThan(1)
  expect(lib.meant('laser lower quiet')!.way).toMatchObject({ longer: 1, louder: 0.45 })
  expect(['off', 'none', '', 'Silent', 'coin'].map(lib.isSilent)).toEqual([true, true, true, true, false])
})

test('a wrong note is told, and so is a sound that is not there', () => {
  expect(() => lib.music.make('mine', { speed: 300, lead: 'c4 h7' })).toThrow('"h7" is no note')
  const told: Error[] = []
  vi.stubGlobal('reportError', (e: Error) => told.push(e))
  lib.sound('moo')
  lib.sound('moo')
  lib.sound('off')
  expect(told.map((e) => e.message.slice(0, 45))).toEqual(['There is no sound "moo". There are: jump, ste'])
})

test('sliders change it by ear', () => {
  const laser = SOUNDS.get('laser')!, win = SOUNDS.get('win')!
  const long = (s: Parameters<typeof lib.waveOf>[0]) => lib.waveOf(s).length
  const way = { higher: 1, longer: 1, louder: 1 }
  for (const s of [laser, win]) {
    expect(long(shape.shaped(s, { ...way, longer: 2 })) / long(s)).toBeGreaterThan(1.6)
    expect(loudest(lib.waveOf(shape.shaped(s, { ...way, louder: 0.5 })))).toBeLessThan(loudest(lib.waveOf(s)) * 0.8)
  }
  expect(isTune(win) && (shape.shaped(win, { ...way, higher: 2 }) as Tune).higher).toBe((win as Tune).higher ?? 0 + 12)
  for (const [name, s] of SOUNDS) for (const r of [0, 0.3, 0.99]) {
    const next = lib.waveOf(shape.another(s, () => r))
    expect(next.every(Number.isFinite) && loudest(next) > 0.01, `${name} ${r}`).toBe(true)
  }
  const drawn = shape.outline(wave([1, 0, 440]), 40)
  expect([drawn.length, Math.max(...drawn) <= 1]).toEqual([40, true])
})
