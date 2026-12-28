// The ready sounds. Most are the numbers of ZzFX, in its order: volume, randomness, pitch, attack, sustain, release,
// shape, curve, slide, deltaSlide, jump, jumpTime, repeat, noise, modulation, crush, delay, sustainVolume, decay,
// tremolo, filter. Those with more than one note are short tunes. All are made for Prometheus.

import type { Tune } from './notes'
import type { Numbers } from './zzfx'

export type Sound = Numbers | Tune
export const isTune = (s: Sound): s is Tune => !Array.isArray(s)

const _ = undefined

export const GROUPS: Record<string, Record<string, Sound>> = {
  hero: {
    jump: [0.32, 0.03, 190, 0.01, 0.05, 0.12, 5, 0.7, 5.5],
    step: [0.16, 0.2, 110, _, 0.005, 0.03, 4, 1.6, -2, _, _, _, _, 1, _, _, _, _, _, _, 900],
    dash: [0.34, 0.05, 500, 0.02, 0.05, 0.14, 4, 1.4, 3, _, _, _, _, 2, _, _, _, 0.7, _, _, 700],
    spring: [0.62, 0.03, 160, 0.01, 0.12, 0.22, 1, 1, 6, -4, _, _, _, _, 14],
    heal: { speed: 420, lead: 'c5 e5 g5 c6 e6 - -', soft: true },
    powerup: [0.23, 0.02, 300, 0.01, 0.38, 0.12, 5, 0.6, 1.5, _, 70, 0.05, 0.06],
    hurt: [0.53, 0.05, 330, 0.005, 0.05, 0.16, 2, 1.2, -4, -1.5, _, _, _, 0.4, _, 0.06],
    die: [0.45, 0.03, 420, 0.01, 0.28, 0.35, 2, 1, -1.3, _, -40, 0.09, 0.1, 0.1, _, 0.08],
  },
  fight: {
    swing: [0.36, 0.1, 620, 0.02, 0.02, 0.11, 4, 1.3, -2.5, _, _, _, _, 2, _, _, _, 0.6, _, _, 1100],
    hit: [0.33, 0.08, 170, _, 0.02, 0.12, 4, 1, -1.5, _, _, _, _, 1.5, _, 0.08],
    squash: [0.72, 0.05, 380, _, 0.03, 0.13, 1, 1.6, -6, 2, _, _, _, 0.3],
    shoot: [0.25, 0.05, 700, _, 0.03, 0.12, 5, 0.6, -5, 1.2, _, _, _, 0.2],
    laser: [0.37, 0.03, 1250, _, 0.05, 0.16, 2, 1.4, -6.5, 1.6],
    zap: [0.47, 0.06, 420, _, 0.08, 0.14, 2, 1.8, 1, _, 260, 0.02, 0.04, 0.6, 60],
    magic: [0.48, 0.02, 700, 0.01, 0.3, 0.3, _, 1.3, _, _, 170, 0.05, 0.07, _, _, _, 0.1],
    fire: [0.63, 0.1, 90, 0.05, 0.14, 0.32, 4, 1.7, -0.3, _, _, _, _, 2.4, _, 0.03, _, 0.6, 0.06, _, -1500],
    explosion: [1.33, 0.1, 110, 0.01, 0.14, 0.62, 4, 1.8, -0.5, _, _, _, _, 0.9, _, 0.2, _, 0.6, 0.08, _, -2600],
    growl: [1.06, 0.08, 82, 0.05, 0.22, 0.26, 2, 1.5, -0.12, _, _, _, 0.045, 0.5, _, _, _, 0.8, _, 0.5, -1800],
  },
  things: {
    coin: [0.34, _, 1047, _, 0.05, 0.26, 1, 1.4, _, _, 521, 0.06],
    gem: [0.4, _, 1319, _, 0.04, 0.4, 0, 1.2, _, _, 660, 0.05, _, _, _, _, 0.09],
    key: [0.3, 0.01, 1400, _, 0.12, 0.14, 1, 1.5, _, _, 330, 0.045, 0.055],
    chest: { speed: 400, lead: 'g4 a4 b4 d5 g5 - - -', second: '. . . . b4 - - -' },
    potion: [0.45, 0.05, 260, 0.01, 0.2, 0.08, 0, 1.2, 2.2, _, 60, 0.05, 0.07],
    door: [1.01, 0.05, 104, 0.02, 0.09, 0.2, 2, 1.3, 0.35, _, _, _, 0.03, 0.4, _, _, _, 0.7, _, 0.4, -1700],
    push: [0.75, 0.1, 70, 0.02, 0.07, 0.08, 4, 1.4, _, _, _, _, _, 1.4, _, 0.05, _, 0.8, _, _, -900],
    place: [0.76, 0.03, 210, _, 0.03, 0.12, 1, 1.4, _, _, 105, 0.05],
    break: [0.53, 0.1, 150, _, 0.04, 0.24, 4, 1.5, -0.7, _, _, _, 0.05, 1.3, _, 0.14, _, 0.6, 0.03],
    splash: [0.48, 0.1, 900, 0.02, 0.06, 0.3, 4, 1.5, -1.6, _, _, _, _, 3, _, _, 0.03, 0.5, 0.05, _, -2600],
  },
  game: {
    start: { speed: 400, lead: 'c5 g5 e5 c6 - -', second: 'e4 - g4 - - -' },
    click: [0.3, _, 640, _, 0.015, 0.04, 1, 1.2],
    no: [0.33, _, 150, 0.005, 0.12, 0.05, 5, 0.8, _, _, -32, 0.08],
    level: { speed: 380, lead: 'c5 e5 g5 e5 g5 c6 - - -', second: '. . c5 . . e5 - - -' },
    win: { speed: 330, lead: 'g4 c5 e5 g5 - e5 g5 c6 - - - -', second: 'e4 g4 c5 e5 - c5 e5 g5 - - - -', bass: 'c3 - - - - g2 - c3 - - - -' },
    lose: { speed: 230, lead: 'e4 d#4 d4 c#4 - - - -', second: 'c4 b3 a#3 a3 - - - -', bass: 'a2 - - - - - - -' },
    secret: { speed: 420, lead: 'e5 b5 g#5 e6 d#6 g#6 - - -', soft: true },
    alarm: [0.2, _, 520, 0.01, 0.42, 0.08, 5, 0.6, _, _, 170, 0.12, 0.24],
    bell: [0.23, _, 1175, _, 0.01, 1.1, _, 0.7],
  },
}

export const SOUNDS = new Map(Object.values(GROUPS).flatMap((g) => Object.entries(g)))

/** What models and people call them as well. */
export const SAME: Record<string, string> = {
  hop: 'jump', leap: 'jump', footstep: 'step', walk: 'step', land: 'step', roll: 'dash', dodge: 'dash', whoosh: 'dash', wind: 'dash', bounce: 'spring', boing: 'spring',
  health: 'heal', heart: 'heal', life: 'heal', regen: 'heal', levelup: 'powerup', upgrade: 'powerup', power: 'powerup', buff: 'powerup', grow: 'powerup', boost: 'powerup',
  damage: 'hurt', ouch: 'hurt', pain: 'hurt', injured: 'hurt', death: 'die', dead: 'die', died: 'die', kill: 'die', killed: 'die',
  sword: 'swing', slash: 'swing', attack: 'swing', melee: 'swing', swipe: 'swing', axe: 'swing', throw: 'swing', punch: 'hit', impact: 'hit', bump: 'hit', smack: 'hit', thud: 'hit', strike: 'hit',
  stomp: 'squash', splat: 'squash', squish: 'squash', defeat: 'squash', slime: 'squash', shot: 'shoot', gun: 'shoot', arrow: 'shoot', bow: 'shoot', fireball: 'fire', flame: 'fire', burn: 'fire',
  lightning: 'zap', electric: 'zap', shock: 'zap', thunder: 'explosion', spell: 'magic', cast: 'magic', teleport: 'magic', portal: 'magic', explode: 'explosion', boom: 'explosion', bomb: 'explosion', blast: 'explosion',
  roar: 'growl', monster: 'growl', enemy: 'growl', boss: 'growl',
  pickup: 'coin', collect: 'coin', gold: 'coin', money: 'coin', loot: 'coin', item: 'coin', score: 'coin', point: 'coin', eat: 'coin', xp: 'gem', diamond: 'gem', crystal: 'gem', sparkle: 'gem', unlock: 'key', treasure: 'chest', reward: 'chest', drink: 'potion', bubble: 'potion',
  open: 'door', close: 'door', gate: 'door', stairs: 'door', drag: 'push', slide: 'push', box: 'push', drop: 'place', put: 'place', equip: 'place', smash: 'break', crack: 'break', crash: 'break', glass: 'break', destroy: 'break', water: 'splash',
  begin: 'start', intro: 'start', select: 'click', button: 'click', menu: 'click', blip: 'click', beep: 'click', tick: 'click', ui: 'click', undo: 'click', error: 'no', wrong: 'no', deny: 'no', denied: 'no', locked: 'no', fail: 'no', invalid: 'no', closed: 'no',
  next: 'level', stage: 'level', complete: 'level', victory: 'win', won: 'win', success: 'win', fanfare: 'win', gameover: 'lose', over: 'lose', lost: 'lose', loss: 'lose', discover: 'secret', found: 'secret', hint: 'secret', warning: 'alarm', alert: 'alarm', siren: 'alarm', danger: 'alarm', ring: 'bell', notification: 'bell', ding: 'bell',
}
