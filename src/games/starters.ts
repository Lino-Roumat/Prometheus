// The games that come with Prometheus, to begin with. They are files of the skill that helps to go on with them, so a
// model reads the same ones.

import above from '../../core/skills/make-a-game/starters/above.html?raw'
import jump from '../../core/skills/make-a-game/starters/jump.html?raw'
import puzzle from '../../core/skills/make-a-game/starters/puzzle.html?raw'
import { levelOf } from '../../libraries/kit/levels'
import { LOOKS } from '../../libraries/kit/looks'
import { LETTERS } from '../../libraries/kit/ready'

const PAGES = { jump, above, puzzle }
export type Starter = keyof typeof PAGES
export const STARTERS = Object.keys(PAGES) as Starter[]
export const pageOf = (kind: Starter) => PAGES[kind].replace(/\r\n/g, '\n').trim()

/** What a card shows of it: the first squares of its first level, each with its colour. */
export function pictureOf(kind: Starter, wide = 20, high = 12): { back: string; squares: { x: number; y: number; colour: string; name: string }[]; wide: number; high: number } {
  const page = pageOf(kind)
  const own = Object.fromEntries([.../looks:\s*\{([^}]*)\}/.exec(page)![1]!.matchAll(/(\w+):\s*'([^']+)'/g)].map(([, name, look]) => [name, look!]))
  const level = levelOf(/levels:\s*\[\s*`([^`]*)`/.exec(page)![1]!)
  // the kit adds the sky by itself
  const sky = kind === 'jump' ? Math.max(0, high - level.high) : 0
  const squares = level.cells.slice(0, high).flatMap((row, y) => row.slice(0, wide).flatMap((letter, x) => {
    const name = LETTERS[letter]
    return name ? [{ x, y: y + sky, name, colour: own[name] ?? LOOKS[name]! }] : []
  }))
  return { back: own.back!, squares, wide: Math.min(wide, level.wide), high: Math.min(high, level.high + sky) }
}
