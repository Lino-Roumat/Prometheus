// Changes a sound without a word about its numbers: higher or lower, longer or shorter, or another one like it.

import { changed, type Way } from '../../libraries/sounds'
import { isTune, type Sound } from '../../libraries/sounds/set'

export function shaped(sound: Sound, way: Way): Sound {
  if (!isTune(sound)) return changed(sound, way)
  return { ...sound, speed: sound.speed / way.longer, higher: (sound.higher ?? 0) + 12 * Math.log2(way.higher), louder: (sound.louder ?? 1) * way.louder }
}

/** Another one of the same kind. `random` is between 0 and 1. */
export function another(sound: Sound, random: () => number = Math.random): Sound {
  const about = (much: number) => much ** (random() * 2 - 1)
  if (isTune(sound)) return { ...sound, speed: sound.speed * about(1.3), higher: Math.round(random() * 14 - 7), soft: random() < 0.4 ? !sound.soft : !!sound.soft }
  const much: Record<number, number> = { 2: 1.5, 4: 1.5, 5: 1.5, 7: 1.3, 8: 1.7, 9: 1.7, 10: 1.4, 11: 1.3, 12: 1.3, 14: 1.3 }
  const made = changed(sound, { higher: 1, longer: 1, louder: 1 }).map((n, i) => (n === undefined || !much[i] ? n : n * about(much[i])))
  // a noise stays a noise, and a tone may get another voice
  if ((made[6] ?? 0) !== 4 && random() < 0.35) made[6] = [0, 1, 2, 5][Math.floor(random() * 4)]
  return made
}

/** How loud it is from its beginning to its end, in so many parts, each from 0 to 1. */
export function outline(wave: Float32Array, parts: number): number[] {
  const long = wave.length / parts
  return Array.from({ length: parts }, (_, i) => {
    let most = 0
    for (let at = Math.floor(i * long); at < (i + 1) * long && at < wave.length; at++) most = Math.max(most, Math.abs(wave[at]!))
    return Math.min(1, most)
  })
}
