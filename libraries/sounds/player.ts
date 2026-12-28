// The way from a wave to the speakers. A browser only lets a page be heard after the person clicked or pressed something
// in it, so the way is opened then, and music that was asked for before begins at that moment.

import { RATE } from './zzfx'

const OFF = 'ready-sounds off'
/** How long the same sound waits before it is heard again, in seconds. Games like to ask in every picture. */
const AGAIN = 0.05
/** So many at the same time are enough. */
const MOST = 14
const MUSIC = 0.38

let way: { context: AudioContext; sounds: GainNode; music: GainNode } | null = null
let going = 0
const last = new Map<string, number>()
let tune: { wave: () => Float32Array; key: string; source?: AudioBufferSourceNode } | null = null
let off = false
try {
  off = localStorage.getItem(OFF) === '1'
} catch {
  // then it is not remembered
}

/** Nobody plays it: Prometheus only tries it out. */
const tried = () => !!(window as { __prometheus?: { tried?: boolean } }).__prometheus?.tried

function open(): typeof way {
  if (way || off || tried() || !navigator.userActivation?.hasBeenActive || typeof AudioContext === 'undefined') return way
  const context = new AudioContext()
  // many at once would be louder than the speakers can be
  const most = context.createDynamicsCompressor()
  most.connect(context.destination)
  const gain = (much: number) => {
    const made = context.createGain()
    made.gain.value = much
    made.connect(most)
    return made
  }
  way = { context, sounds: gain(0.7), music: gain(MUSIC) }
  // nobody wants music from a window that can't be seen
  document.addEventListener('visibilitychange', () => void (document.hidden ? context.suspend() : context.resume()))
  return way
}

function source(context: AudioContext, wave: Float32Array): AudioBufferSourceNode {
  const buffer = context.createBuffer(1, Math.max(1, wave.length), RATE)
  buffer.getChannelData(0).set(wave)
  return Object.assign(context.createBufferSource(), { buffer })
}

export function play(key: string, wave: () => Float32Array) {
  const to = open()
  if (!to || off) return
  const now = performance.now() / 1000
  if (now - (last.get(key) ?? -9) < AGAIN || going >= MOST) return
  last.set(key, now)
  if (to.context.state === 'suspended' && !document.hidden) void to.context.resume()
  const one = source(to.context, wave())
  one.connect(to.sounds)
  one.onended = () => going--
  going++
  one.start()
}

let waits = false
/** Goes round until another one comes, or null. */
export function goRound(key: string, wave: (() => Float32Array) | null) {
  if (!waits) for (const what of ['pointerup', 'keydown', 'touchend'] as const) addEventListener(what, begin, { capture: true, passive: true })
  waits = true
  if (tune?.key === key && wave) return
  tune?.source?.stop()
  tune = wave && { key, wave }
  begin()
}

function begin() {
  if (off || !tune || tune.source) return
  const to = open()
  if (!to) return
  if (to.context.state === 'suspended' && !document.hidden) void to.context.resume()
  tune.source = Object.assign(source(to.context, tune.wave()), { loop: true })
  tune.source.connect(to.music)
  tune.source.start()
}

export const isOn = () => !off
export function turn(on: boolean) {
  off = !on
  try {
    localStorage.setItem(OFF, on ? '0' : '1')
  } catch {
    // then only for now
  }
  if (off) {
    tune?.source?.stop()
    if (tune) delete tune.source
  } else begin()
}
/** From 0 to 1, for sounds and music together. */
export function louder(much: number) {
  const to = open()
  if (!to) return
  to.sounds.gain.value = 0.7 * much
  to.music.gain.value = MUSIC * much
}
