// Sounds by name. They are written as numbers and made while the game runs, so there are no files.

import { get, names, play as playOne, context, preload, unlockAudio } from 'plinkfx'
import { pageWords } from './pictures.js'
import { trouble } from './trouble.js'

/** Words that people and models use for a sound that has another name. */
const ALSO = {
  'double-jump': 'jump-double', bomb: 'explosion-big', collect: 'coin', bonus: 'powerup', item: 'pickup-item', points: 'coin', die: 'lose', death: 'lose', dead: 'lose', gameover: 'game-over', win: 'victory', won: 'victory', lost: 'lose', goal: 'level-complete',
  bounce: 'spring', boing: 'spring', shoot: 'laser', shot: 'laser', boom: 'explosion', bang: 'explosion', walk: 'step-grass', step: 'step-grass', door: 'door-open', push: 'slide', enemy: 'enemy-die', wrong: 'error',
  right: 'ding-correct', correct: 'ding-correct', start: 'round-start', life: 'extra-life', damage: 'hurt', bump: 'thud', throw: 'whoosh', chest: 'chest-open', magic: 'spell-cast', rain: 'rain-loop', engine: 'engine-idle',
}
const own = {}

/** A sound of the game's own, made of layers such as `{ wave: 'square', freq: 440, to: 880, d: 0.2 }`. */
export function makeSound(name, sound) {
  own[name] = Array.isArray(sound) ? { layers: sound } : sound.layers ? sound : { layers: [sound] }
}

/** A sound file of the person. */
const FILE = /^data:audio|\.(?:mp3|wav|ogg|m4a)$/i
const files = new Map()
function playFile(name, { volume = 1, loop = false } = {}) {
  if (!files.has(name)) files.set(name, new Audio(name))
  // the same one can sound twice at a time
  const sound = files.get(name).cloneNode()
  Object.assign(sound, { volume: Math.min(1, volume), loop })
  sound.play().catch((e) => e.name === 'NotAllowedError' ? undefined : trouble(`The sound "${name.slice(0, 80)}" can't be played.`))
  return { stop: () => sound.pause() }
}

function find(name) {
  if (own[name]) return own[name]
  const plain = String(name).toLowerCase().replace(/[\s_]+/g, '-').replace(/-?(?:sound|sfx)$/, '')
  const known = ALSO[plain] ?? plain
  if (names.includes(known)) return get(known)
  return names.includes(known.split('-')[0]) ? get(known.split('-')[0]) : null
}

/** Kaplay's `play`, for the names of the kit too. */
export const player = (usual) => (name, options = {}) => {
  if (typeof name !== 'string') return usual(name, options)
  if (FILE.test(name)) return playFile(name, options)
  const sound = find(name)
  if (sound) return playOne(sound, { volume: options.volume, loop: options.loop, rate: options.speed })
  if (window.getSound(name)) return usual(name, options)
  trouble(`There is no sound "${name}". Some that there are: coin, jump, hurt, hit, stomp, spring, explosion, laser, powerup, level-complete, victory, game-over, door-open, click`)
}

export function getSoundsReady() {
  unlockAudio()
  preload([...new Set([...pageWords().matchAll(/\bplay\(\s*['"]([\w -]+)['"]/g)].map(([, name]) => find(name)).filter(Boolean))], 2)
}

// Music: four chords, a bass, a tune that follows them, and a beat. In half steps from the first note.
const TUNES = {
  happy: { speed: 132, first: 60, chords: [[0, 4, 7], [9, 12, 16], [5, 9, 12], [7, 11, 14]], tune: [0, 1, 2, 1, 2, 1, 0, 2], beat: 1, wave: 'triangle' },
  adventure: { speed: 120, first: 57, chords: [[0, 3, 7], [8, 12, 15], [3, 7, 10], [10, 14, 17]], tune: [0, 2, 1, 2, 0, 2, 1, 2], beat: 1, wave: 'square' },
  calm: { speed: 78, first: 60, chords: [[0, 4, 11], [5, 9, 16], [9, 12, 16], [7, 11, 14]], tune: [0, 1, 2, 1, 2, 1, 2, 1], beat: 0, wave: 'sine' },
  tense: { speed: 104, first: 52, chords: [[0, 3, 7], [0, 3, 8], [0, 3, 7], [-1, 3, 6]], tune: [0, 0, 1, 0, 0, 2, 1, 0], beat: 0.6, wave: 'square' },
  space: { speed: 96, first: 55, chords: [[0, 7, 14], [3, 10, 17], [5, 12, 19], [-2, 5, 14]], tune: [0, 1, 2, 1, 0, 2, 1, 2], beat: 0.5, wave: 'sine' },
  fast: { speed: 160, first: 57, chords: [[0, 3, 7], [5, 8, 12], [7, 10, 14], [0, 3, 7]], tune: [0, 1, 2, 0, 1, 2, 1, 2], beat: 1, wave: 'square' },
}
let running = null

/** Plays a tune over and over: `music('happy')`. `music(null)` stops it. */
export function music(name, { volume = 0.5 } = {}) {
  if (running?.name === name) return
  running?.stop()
  running = null
  if (!name) return
  if (FILE.test(name)) {
    let playing = null
    const c = context()
    // a browser is silent until somebody presses something
    const begin = () => (c.state === 'running' ? (playing ??= playFile(name, { volume, loop: true })) : timer = setTimeout(begin, 200))
    let timer = setTimeout(begin)
    running = { name, stop: () => (clearTimeout(timer), playing?.stop()) }
    return
  }
  const t = TUNES[name]
  if (!t) return trouble(`There is no music "${name}". There are: ${Object.keys(TUNES).join(', ')}`)
  const c = context()
  const out = c.createGain()
  out.gain.value = volume * 0.5
  out.connect(c.destination)
  const half = 30 / t.speed
  const tone = (at, note, long, loud, wave) => {
    const o = c.createOscillator()
    const g = c.createGain()
    o.type = wave
    o.frequency.value = 440 * 2 ** ((note - 69) / 12)
    g.gain.setValueAtTime(0, at)
    g.gain.linearRampToValueAtTime(loud, at + 0.012)
    g.gain.exponentialRampToValueAtTime(0.0008, at + long)
    o.connect(g).connect(out)
    o.start(at)
    o.stop(at + long + 0.02)
  }
  const noise = c.createBuffer(1, c.sampleRate * 0.05, c.sampleRate)
  noise.getChannelData(0).forEach((_, i, all) => (all[i] = (Math.random() * 2 - 1) * (1 - i / all.length) ** 3))
  const tick = (at, loud) => {
    const s = c.createBufferSource()
    const g = c.createGain()
    const f = c.createBiquadFilter()
    f.type = 'highpass'
    f.frequency.value = 5000
    g.gain.value = loud
    s.buffer = noise
    s.connect(f).connect(g).connect(out)
    s.start(at)
  }
  const soft = t.wave === 'square' ? 0.07 : 0.2
  let step = 0
  let at = 0
  const timer = setInterval(() => {
    if (c.state !== 'running') return
    // after a pause it goes on from now, not with all it missed
    if (at < c.currentTime) at = c.currentTime + 0.05
    while (at < c.currentTime + 0.3) {
      const chord = t.chords[Math.floor(step / 8) % 4]
      const n = step % 8
      if (n % 4 === 0) tone(at, t.first - 24 + chord[0], half * 3, 0.32, 'triangle')
      tone(at, t.first + 12 * (step % 32 > 15 && n > 5 ? 1 : 0) + chord[t.tune[n]], half * 1.6, soft, t.wave)
      if (t.beat) {
        if (n % 4 === 0) tone(at, 36, 0.12, 0.5 * t.beat, 'sine')
        tick(at, (n % 4 === 2 ? 0.35 : 0.1) * t.beat)
      }
      step++
      at += half
    }
  }, 100)
  running = { name, stop: () => (clearInterval(timer), out.gain.setTargetAtTime(0, c.currentTime, 0.05)) }
}
