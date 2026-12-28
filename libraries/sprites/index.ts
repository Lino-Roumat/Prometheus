// Ready pixel pictures for games. A page asks for one by its name, and may choose its colour: `sprite('slime', 'purple')`.
// It gets a small canvas, which can be drawn anywhere. A model that can draw makes its own with `sprite.make`.

import { COLOURS, colourOf, letters } from './colours'
import { GROUPS, mirrored, SIZE, spriteOf, SPRITES, type Sprite } from './set'
import { walk } from './walk'

/** Each with its four pictures of walking. The first one stands. */
const drawn = new Map<string, HTMLCanvasElement[]>()
const ours = new WeakSet<object>()
export const isSprite = (picture: unknown) => typeof picture === 'object' && picture !== null && ours.has(picture)

/** `rows` are its own, or those of one of its steps. */
export function draw({ colour, own }: Pick<Sprite, 'colour' | 'own'>, rows: string[], chosen: string | null): HTMLCanvasElement {
  const canvas = Object.assign(document.createElement('canvas'), { width: Math.max(...rows.map((r) => r.length)), height: rows.length })
  const pen = canvas.getContext('2d')!
  const colours = { ...letters(chosen ?? colourOf(colour) ?? COLOURS.grey!), ...own }
  rows.forEach((row, y) => [...row].forEach((letter, x) => {
    const pixel = colours[letter]
    if (!pixel) return
    pen.fillStyle = pixel
    pen.fillRect(x, y, 1, 1)
  }))
  return canvas
}

/** Which sprite and which colour these words mean, such as "slime purple". Null when no sprite is called so. */
export function meant(words: string): { sprite: Sprite; colour: string | null } | null {
  // "dark-knight" is a knight, unless somebody made one with this very name
  const all = words.trim().split(/[\s,]+/).flatMap((w) => (SPRITES.has(w.toLowerCase()) ? [w] : w.split(/[_-]+/)))
  const sprite = all.map(spriteOf).findLast((s) => s)
  return sprite ? { sprite, colour: all.map(colourOf).find((c) => c) ?? null } : null
}

function all(name: string, colour: string): HTMLCanvasElement[] {
  const key = `${name} ${colour}`.trim()
  const there = drawn.get(key)
  if (there) return there
  const what = meant(key)
  if (!what) throw new Error(`There is no sprite "${name}". There are: ${[...SPRITES.keys()].join(', ')}.`)
  const made = walk(what.sprite.rows).map((rows) => draw(what.sprite, rows, what.colour))
  drawn.set(key, made)
  made.forEach((canvas) => ours.add(canvas))
  return made
}

export function sprite(name: string, colour = ''): HTMLCanvasElement {
  return all(name, colour)[0]!
}

/** Four of them, to be shown one after the other while it walks. */
sprite.walk = (name: string, colour = '') => all(name, colour)
/** For `<img>`, for styles, and for Phaser. */
sprite.url = (name: string, colour = '') => sprite(name, colour).toDataURL()
/** The names, in groups. */
sprite.names = Object.fromEntries(Object.entries(GROUPS).map(([group, all]) => [group, all.map((s) => s.name)]))
/** One that isn't there yet. 16 rows of 8 letters are its left half. `own` gives colours to letters, besides the usual ones. */
sprite.make = (name: string, rows: string | string[], colour = 'grey', own: Record<string, string> = {}) => {
  const lines = typeof rows === 'string' ? rows.trim().split('\n').map((r) => r.trim()) : rows
  const one = name.toLowerCase()
  SPRITES.set(one, { name: one, colour, rows: lines.length === SIZE ? lines.map(mirrored) : lines, own })
  for (const key of drawn.keys()) if (key.toLowerCase().includes(one)) drawn.delete(key)
  return sprite(one)
}
