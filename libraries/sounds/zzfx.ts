/*! The sounds are made with ZzFX (Zuper Zmall Zound Zynth) by Frank Force, https://github.com/KilledByAPixel/ZzFX

MIT License. Copyright (c) 2019 Frank Force. Permission is hereby granted, free of charge, to any person obtaining a copy of this software and associated documentation files (the "Software"), to deal in the Software without restriction, including without limitation the rights to use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies of the Software, and to permit persons to whom the Software is furnished to do so, subject to the following conditions: The above copyright notice and this permission notice shall be included in all copies or substantial portions of the Software. THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE. */

// Its part that turns numbers into a wave, version 1.4.0, with types. The package itself opens the way to the speakers
// as soon as it is loaded, also in a game that is only being tried out. That part is our own, see player.ts.

/** Up to 21 numbers, in the order of ZzFX. A gap has the usual value. */
export type Numbers = (number | undefined)[]

export const RATE = 44100
const USUAL = [1, 0.05, 220, 0, 0, 0.1, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0]
/** What the numbers are, in their order. */
export const PARTS = ['volume', 'randomness', 'pitch', 'attack', 'sustain', 'release', 'shape', 'curve', 'slide', 'deltaSlide', 'jump', 'jumpTime', 'repeat', 'noise', 'modulation', 'crush', 'delay', 'sustainVolume', 'decay', 'tremolo', 'filter'] as const
export type Part = (typeof PARTS)[number]

export function wave(numbers: Numbers, random: () => number = Math.random): Float32Array {
  const [volume, randomness, pitch, attacks, sustains, releases, shape, curve, slides, deltas, jumps, jumpTimes, repeats, noise, modulations, crushes, delays, sustainVolume, decays, tremolo, cut] = USUAL.map((n, i) => numbers[i] ?? n) as [number, number, number, number, number, number, number, number, number, number, number, number, number, number, number, number, number, number, number, number, number]
  const PI2 = Math.PI * 2
  const { abs, sin } = Math
  const sign = (v: number) => (v < 0 ? -1 : 1)
  let slide = (slides * 500 * PI2) / RATE / RATE
  const startSlide = slide
  let frequency = (pitch * (1 + randomness * 2 * random() - randomness) * PI2) / RATE
  let startFrequency = frequency
  let [turns, again, crush, jump] = [0, 0, 0, 1]
  let [t, s] = [0, 0]

  // a filter that lets only the high or the low through
  const w = (PI2 * abs(cut) * 2) / RATE
  const [cos, alpha] = [Math.cos(w), sin(w) / 4]
  const a0 = 1 + alpha
  const [a1, a2, b0, b1] = [(-2 * cos) / a0, (1 - alpha) / a0, (1 + sign(cut) * cos) / 2 / a0, -(sign(cut) + cos) / a0]
  let [x1, x2, y1, y2] = [0, 0, 0, 0]

  // without the first few it would click
  const attack = attacks * RATE || 9
  const [decay, sustain, release, delay] = [decays * RATE, sustains * RATE, releases * RATE, delays * RATE]
  const deltaSlide = (deltas * 500 * PI2) / RATE ** 3
  const modulation = (modulations * PI2) / RATE
  const pitchJump = (jumps * PI2) / RATE
  const jumpTime = jumpTimes * RATE
  const repeat = Math.floor(repeats * RATE)
  const length = Math.max(0, Math.floor(attack + decay + sustain + release + delay))
  const made = new Float32Array(length)

  for (let i = 0; i < length; made[i++] = s * volume) {
    if (!(++crush % Math.floor(crushes * 100))) {
      s = shape > 4 ? ((t / PI2) % 1 < curve / 2 ? 1 : -1)
        : shape > 3 ? sin(t ** 3)
        : shape > 2 ? Math.max(Math.min(Math.tan(t), 1), -1)
        : shape > 1 ? 1 - ((((2 * t) / PI2) % 2) + 2) % 2
        : shape ? 1 - 4 * abs(Math.round(t / PI2) - t / PI2)
        : sin(t)
      s = (repeat ? 1 - tremolo + tremolo * sin((PI2 * i) / repeat) : 1) * (shape > 4 ? s : sign(s) * abs(s) ** curve) * (
        i < attack ? i / attack
        : i < attack + decay ? 1 - ((i - attack) / decay) * (1 - sustainVolume)
        : i < attack + decay + sustain ? sustainVolume
        : i < length - delay ? ((length - i - delay) / release) * sustainVolume
        : 0)
      if (delay) s = s / 2 + (delay > i ? 0 : ((i < length - delay ? 1 : (length - i) / delay) * made[Math.floor(i - delay)]!) / 2 / volume)
      if (cut) {
        const y = b0 * x2 + b1 * x1 + b0 * s - a2 * y2 - a1 * y1;
        [x2, x1, y2, y1] = [x1, s, y1, y]
        s = y
      }
    }
    frequency += slide += deltaSlide
    const f = frequency * Math.cos(modulation * turns++)
    t += f + f * noise * (((i * i * PI2) % 2) - 1)
    if (jump && ++jump > jumpTime) {
      frequency += pitchJump
      startFrequency += pitchJump
      jump = 0
    }
    if (repeat && !(++again % repeat)) {
      frequency = startFrequency
      slide = startSlide
      jump ||= 1
    }
  }
  return made
}
