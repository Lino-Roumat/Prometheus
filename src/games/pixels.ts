// Drawing a sprite by hand. A sprite is rows of letters, one for each pixel, see libraries/sprites.

import { SPRITES, type Sprite } from '../../libraries/sprites/set'

/** What the person draws on. */
export interface Drawing {
  name: string
  /** Its main colour, by name or as #rrggbb. The letters 1 to 4 are its tones. */
  colour: string
  rows: string[]
  own?: Sprite['own']
}
export const NOTHING = '.'
export const EMPTY: string[] = Array(16).fill(NOTHING.repeat(16))

/** Both sides are the same, as in everybody who looks to the front. */
export const isEven = (rows: string[]) => rows.every((r) => r === [...r].reverse().join(''))

type Spot = [x: number, y: number]
export const at = (rows: string[], [x, y]: Spot): string | undefined => rows[y]?.[x]

function set(rows: string[], spots: Spot[], letter: string): string[] {
  const out = rows.map((r) => [...r])
  for (const [x, y] of spots) if (out[y]?.[x] !== undefined) out[y]![x] = letter
  return out.map((r) => r.join(''))
}
/** The same place on the other side. */
const other = (rows: string[], [x, y]: Spot): Spot => [(rows[y]?.length ?? 0) - 1 - x, y]

/** From one place to the next in a straight line. A quick finger skips pixels. */
function line([x, y]: Spot, [toX, toY]: Spot): Spot[] {
  const far = Math.max(Math.abs(toX - x), Math.abs(toY - y), 1)
  return Array.from({ length: far + 1 }, (_, n): Spot => [Math.round(x + ((toX - x) * n) / far), Math.round(y + ((toY - y) * n) / far)])
}

/** `both` draws the same on the other side. */
export function drawn(rows: string[], from: Spot, to: Spot, letter: string, both: boolean): string[] {
  const spots = line(from, to)
  return set(rows, both ? spots.flatMap((s) => [s, other(rows, s)]) : spots, letter)
}

/** Every pixel of the same colour that hangs together with this one. */
export function filled(rows: string[], spot: Spot, letter: string, both: boolean): string[] {
  const one = (rows: string[], from: Spot): string[] => {
    const was = at(rows, from)
    if (was === undefined || was === letter) return rows
    const seen = new Set<string>()
    const next: Spot[] = [from]
    const spots: Spot[] = []
    for (let s = next.pop(); s; s = next.pop()) {
      if (at(rows, s) !== was || seen.has(s.join())) continue
      seen.add(s.join())
      spots.push(s)
      const [x, y] = s
      next.push([x + 1, y], [x - 1, y], [x, y + 1], [x, y - 1])
    }
    return set(rows, spots, letter)
  }
  const out = one(rows, spot)
  return both ? one(out, other(rows, spot)) : out
}

/** The ready one with the same name and the same pixels, so that nothing has to be written down for it. */
export function readyOf({ name, rows }: Drawing): Sprite | undefined {
  const ready = SPRITES.get(name)
  return ready && ready.rows.join() === rows.join() ? ready : undefined
}

/** A name that a game can say: one word in small letters. */
export const nameFrom = (words: string) => words.toLowerCase().normalize('NFD').replace(/\p{M}/gu, '').replace(/[^a-z0-9]+/g, '-').replace(/^-+|-+$/g, '').slice(0, 24)
