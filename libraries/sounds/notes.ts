// Short tunes, written as notes: "c5 e5 - g5 . ". Each is half a beat long, `-` holds the note before, and `.` is silence.
// What is shorter than the longest part begins again until that one ends.

import { RATE, wave, type Numbers } from './zzfx'

export interface Tune {
  /** Beats in a minute. */
  speed: number
  lead?: string
  second?: string
  bass?: string
  /** k: the deep one, s: the bright one, h: the short one. */
  drums?: string
  /** Round tones instead of the sharp ones of an old console. */
  soft?: boolean
  /** So many half tones, up or down. */
  higher?: number
  /** Times as loud. */
  louder?: number
}

const TONES = ['c', 'c#', 'd', 'd#', 'e', 'f', 'f#', 'g', 'g#', 'a', 'a#', 'b']
const FLAT: Record<string, string> = { db: 'c#', eb: 'd#', gb: 'f#', ab: 'g#', bb: 'a#' }

/** How high it is, in waves a second. Null when it is no note. */
export function pitchOf(note: string): number | null {
  const [, name = '', octave] = /^([a-g][#b]?)(\d)$/.exec(note.toLowerCase()) ?? []
  const tone = TONES.indexOf(FLAT[name] ?? name)
  return tone < 0 ? null : 440 * 2 ** ((tone - 9) / 12 + Number(octave) - 4)
}

/** The notes of a part, without what is only there to read it better. */
export const notesOf = (part = '') => part.split(/[\s|]+/).filter(Boolean)

const DRUMS: Record<string, Numbers> = {
  k: [0.8, 0, 130, 0, 0.02, 0.13, 0, 1, -2.4],
  s: [0.32, 0, 230, 0, 0.02, 0.11, 4, 1.4, 0, 0, 0, 0, 0, 2.5, 0, 0, 0, 1, 0, 0, 1200],
  h: [0.13, 0, 3000, 0, 0.004, 0.035, 4, 1, 0, 0, 0, 0, 0, 4, 0, 0, 0, 1, 0, 0, 5000],
}
/** How a part sounds: a note of this height, which is held for this many seconds. */
const VOICES: Record<'lead' | 'second' | 'bass', (pitch: number, held: number, soft: boolean) => Numbers> = {
  lead: (pitch, held, soft) => [soft ? 0.3 : 0.15, 0, pitch, 0.006, held * 0.5, held * 0.45 + 0.05, soft ? 1 : 5, soft ? 1.3 : 0.5, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0.7, held * 0.2],
  second: (pitch, held, soft) => [soft ? 0.16 : 0.08, 0, pitch, 0.006, held * 0.3, held * 0.5 + 0.05, soft ? 0 : 5, soft ? 1 : 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0.7, held * 0.2],
  bass: (pitch, held) => [0.42, 0, pitch, 0.006, held * 0.55, held * 0.35 + 0.03, 1, 0.9, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0.8, held * 0.1],
}

/** How long it is, in half beats. */
export const longest = (t: Tune) => Math.max(1, ...[t.lead, t.second, t.bass, t.drums].map((p) => notesOf(p).length))

/** All of it as one wave. When it goes round, what still sounds at its end goes on at its beginning. `higher` is a factor. */
export function played(tune: Tune, round: boolean, higher = 1, quicker = 1): Float32Array {
  higher *= 2 ** ((tune.higher ?? 0) / 12)
  const step = 30 / (tune.speed * quicker)
  const steps = longest(tune)
  const length = Math.round((steps * step + (round ? 0 : 0.25)) * RATE)
  const all = new Float32Array(length)
  const add = (numbers: Numbers, at: number) => {
    const from = Math.round(at * step * RATE)
    const one = wave(numbers, () => 0.5)
    for (let i = 0; i < one.length; i++) {
      const to = from + i
      if (to < length) all[to]! += one[i]!
      else if (round) all[to % length]! += one[i]!
    }
  }
  for (const part of ['lead', 'second', 'bass'] as const) {
    const notes = notesOf(tune[part])
    if (!notes.length) continue
    for (let at = 0; at < steps; at++) {
      const pitch = pitchOf(notes[at % notes.length]!)
      if (pitch === null) continue
      let held = 1
      while (at + held < steps && notes[(at + held) % notes.length] === '-') held++
      add(VOICES[part](pitch * higher, held * step, !!tune.soft), at)
    }
  }
  const drums = notesOf(tune.drums)
  if (drums.length) for (let at = 0; at < steps; at++) {
    const drum = DRUMS[drums[at % drums.length]!]
    if (drum) add(drum, at)
  }
  const { louder = 1 } = tune
  return louder === 1 ? all : all.map((s) => s * louder)
}
