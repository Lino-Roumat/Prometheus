// What is heard in a game when something happens. A game names it like the looks of its pieces: `sounds: { coin: 'gem' }`.

import { isSilent, music, sound } from '../sounds'
import type { Piece } from './game'

/** The pieces, and what else can happen. */
export const NOISES: Record<string, string> = {
  start: 'start', jump: 'jump', coin: 'coin', heart: 'heal', key: 'key', enemy: 'squash', hurt: 'hurt', spring: 'spring',
  door: 'level', closed: 'no', step: 'step', box: 'push', goal: 'place', win: 'win', lose: 'lose',
}
/** How long the hero has to be away from a closed door before it says no again, in seconds. */
const PATIENT = 0.5

export class Noises {
  private asked = -9

  /** `false` for a game without any. */
  constructor(private own: Record<string, string> | false = {}, private tune = '') {}

  get any() {
    return this.own !== false
  }

  /** What is heard for the first of these that has a sound. */
  private heard = (...names: (string | undefined)[]) => names.map((n) => (n ? (this.own || {})[n] ?? NOISES[n] : undefined)).find((h) => h !== undefined)

  make(...names: (string | undefined)[]) {
    this.hear(this.heard(...names))
  }
  private hear(what?: string) {
    if (this.own !== false && what && !isSilent(what)) sound(what)
  }

  /** A piece went away. */
  gone = (name: string, piece: Piece) => this.hear(piece.sound ?? this.heard(name, piece.is))
  knows = (name: string, piece: Piece) => (piece.sound ?? this.heard(name, piece.is)) !== undefined

  /** The door is asked in every picture while the hero stands in front of it. */
  closed() {
    const now = performance.now() / 1000
    if (now - this.asked > PATIENT) this.make('closed')
    this.asked = now
  }

  play = () => music(this.own === false ? '' : this.tune)
  quiet = () => music('')
}
