// Ready sounds and music for games, made from numbers while the game runs, without any file. A page asks for one by its
// name: `sound('coin')`, or `sound('laser low')`. Music goes round until it is told to stop: `music('dungeon')`.

import { longest, notesOf, pitchOf, played, type Tune } from './notes'
import { goRound, isOn, louder, play, turn } from './player'
import { GROUPS, isTune, SAME, SOUNDS, type Sound } from './set'
import { SAME_TUNE, TUNES } from './tunes'
import { wave, type Numbers } from './zzfx'

/** What these words do to a sound, such as "laser low". */
export interface Way { higher: number; longer: number; louder: number }
const WORDS: Record<string, Partial<Way>> = { high: { higher: 1.4 }, low: { higher: 0.68 }, long: { longer: 1.7 }, short: { longer: 0.55 }, loud: { louder: 1.5 }, quiet: { louder: 0.45 }, soft: { louder: 0.45 } }
const wayOf = (word: string) => WORDS[word] ?? WORDS[word.replace(/er$/, '')]
const SILENT = /^(?:off|none|no sound|silent|silence|mute|false)?$/

/** The words in it, also when it is written as one, such as "enemyHit" or "coin_pickup". */
const wordsOf = (said: string) => said.replace(/([a-z])([A-Z])/g, '$1 $2').toLowerCase().split(/[\s,_-]+/).filter(Boolean)

function find<T>(all: Map<string, T>, same: Record<string, string>, said: string): T | undefined {
  const words = wordsOf(said).filter((w) => !wayOf(w) || all.has(w))
  const one = (w: string) => all.get(w) ?? all.get(w.replace(/s$/, '')) ?? all.get(same[w] ?? same[w.replace(/s$/, '')] ?? '')
  return all.get(said.trim().toLowerCase()) ?? one(words.join('')) ?? words.map(one).findLast((s) => s)
}

/** Which sound these words mean, and how it is played. Null when none is called so. */
export function meant(said: string): { sound: Sound; way: Way } | null {
  const sound = find(SOUNDS, SAME, said)
  if (!sound) return null
  const way = { higher: 1, longer: 1, louder: 1 }
  for (const word of wordsOf(said)) for (const [what, much] of Object.entries(wayOf(word) ?? {})) if (!SOUNDS.has(word)) way[what as keyof Way] *= much
  return { sound, way }
}
export const isSilent = (said: string) => SILENT.test(said.trim().toLowerCase())

/** Its numbers, played in another way: higher or lower, longer or shorter. */
export function changed(numbers: Numbers, { higher, longer, louder }: Way): Numbers {
  const by: Record<number, number> = { 0: louder, 2: higher, 3: longer, 4: longer, 5: longer, 8: higher / longer, 9: higher / longer ** 2, 10: higher, 11: longer, 12: longer, 16: longer, 18: longer, 20: higher }
  const usual: Record<number, number> = { 0: 1, 2: 220, 5: 0.1 }
  return Array.from({ length: Math.max(6, numbers.length) }, (_, i) => {
    const n = numbers[i] ?? usual[i]
    return n === undefined ? undefined : n * (by[i] ?? 1)
  })
}

export function waveOf(sound: Sound, way: Way = { higher: 1, longer: 1, louder: 1 }): Float32Array {
  if (!isTune(sound)) return wave(changed(sound, way))
  const all = played(sound, false, way.higher, 1 / way.longer)
  return way.louder === 1 ? all : all.map((s) => s * way.louder)
}

const told = new Set<string>()
/** Told once, so a game goes on without this sound and whoever made it hears of it. */
function unknown(kind: string, name: string, there: Iterable<string>) {
  if (told.has(name)) return
  told.add(name)
  reportError(new Error(`There is no ${kind} "${name}". There are: ${[...there].join(', ')}.`))
}

export function sound(name: string): void {
  if (isSilent(name)) return
  const what = meant(name)
  if (!what) return unknown('sound', name, SOUNDS.keys())
  // one that is asked for again and again is a little different each time, so it is made anew
  play(name, () => waveOf(what.sound, what.way))
}
/** The names, in groups. */
sound.names = Object.fromEntries(Object.entries(GROUPS).map(([group, all]) => [group, Object.keys(all)]))
/** One that isn't there yet: the numbers of ZzFX, or notes such as `{ speed: 400, lead: 'c5 e5 g5 - -' }`. */
sound.make = (name: string, what: Sound) => {
  SOUNDS.set(name.toLowerCase(), what)
}
Object.defineProperty(sound, 'on', { get: isOn, set: (on: unknown) => turn(!!on) })
Object.defineProperty(sound, 'volume', { set: (much: unknown) => louder(Math.max(0, Math.min(1, Number(much) || 0))) })

export const tuneOf = (name: string): Tune | undefined => find(TUNES, SAME_TUNE, name)

/** `music('')` and `music(null)` end it. */
export function music(name?: string | null): void {
  if (!name || isSilent(name)) return goRound('', null)
  const tune = tuneOf(name)
  if (!tune) return unknown('music', name, TUNES.keys())
  goRound(name, () => played(tune, true))
}
music.stop = () => goRound('', null)
music.names = [...TUNES.keys()]
/** Parts of the same length, each with notes such as "a4 - c5 . ". Every note is half a beat. */
music.make = (name: string, tune: Tune) => {
  for (const part of [tune.lead, tune.second, tune.bass]) {
    const wrong = notesOf(part).find((n) => n !== '-' && n !== '.' && pitchOf(n) === null)
    if (wrong) throw new Error(`"${wrong}" is no note. Notes are written like c4, f#5 or bb3, "-" holds the note before, and "." is silence.`)
  }
  if (longest(tune) > 1024) throw new Error('This music is too long.')
  TUNES.set(name.toLowerCase(), tune)
}

export type SoundOn = typeof sound & { on: boolean; volume: number }
