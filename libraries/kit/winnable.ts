// Whether a level can be won at all. It is easy to draw a wall without looking what lies behind it, for people as well
// as for models. Only what is certain is said: how far a jump goes is not looked at.

import type { Level } from './levels'
import { LETTERS } from './ready'

const WAYS = [[1, 0], [-1, 0], [0, 1], [0, -1]] as const
/** So long it is tried, in milliseconds. The page stands still meanwhile. */
const MOST = 300

/** The squares of a level by number, from the top left. */
class Squares {
  readonly all: string[]
  constructor(private level: Level) {
    this.all = level.cells.flat()
  }
  of = (letter: string) => this.all.flatMap((l, at) => (l === letter ? [at] : []))
  /** The one beside it. -1 for a wall, and outside of the level. */
  beside(at: number, [x, y]: readonly [number, number]): number {
    const { wide, high } = this.level
    const [column, row] = [(at % wide) + x, Math.floor(at / wide) + y]
    const to = row * wide + column
    return column < 0 || row < 0 || column >= wide || row >= high || this.all[to] === '#' ? -1 : to
  }
  /** Wherever somebody gets to from there. */
  reach(from: number, blocked = new Set<number>()): Set<number> {
    const seen = new Set([from])
    for (const at of seen) for (const way of WAYS) {
      const to = this.beside(at, way)
      if (to >= 0 && !blocked.has(to)) seen.add(to)
    }
    return seen
  }
}

/** Whether all goals can get a box. Null when it can't be told in a short time. */
function solvable(s: Squares, hero: number, boxes: number[], goals: number[]): boolean | null {
  // from where a box can still be pushed to a goal, found by pulling it away from there
  const alive = new Set(goals)
  for (const at of alive) for (const way of WAYS) {
    const from = s.beside(at, way)
    if (from >= 0 && s.beside(from, way) >= 0) alive.add(from)
  }
  const spare = boxes.length - goals.length
  const end = performance.now() + MOST
  const states: [number, number[]][] = [[hero, boxes]]
  const known = new Set<string>()
  for (const [at, now] of states) {
    if (goals.every((g) => now.includes(g))) return true
    const blocked = new Set(now)
    const reach = s.reach(at, blocked)
    // the same boxes, and the hero on the same side of them
    const name = `${Math.min(...reach)} ${[...now].sort((a, b) => a - b).join()}`
    if (known.has(name)) continue
    known.add(name)
    if (performance.now() > end) return null
    for (const box of now) for (const way of WAYS) {
      const to = s.beside(box, way)
      const behind = s.beside(box, [-way[0], -way[1]])
      if (to < 0 || behind < 0 || blocked.has(to) || !reach.has(behind)) continue
      const next = now.map((b) => (b === box ? to : b))
      if (next.filter((b) => !alive.has(b)).length <= spare) states.push([box, next])
    }
  }
  return false
}

/** Why this level can't be won, in words that help to repair it. Empty when it can, or when that isn't certain. */
export function whyLost(level: Level, kind: string): string {
  const s = new Squares(level)
  const [hero] = s.of('H')
  // a piece of the game's own can change everything
  if (hero === undefined || s.all.some((l) => /\S/.test(l) && !'._'.includes(l) && !LETTERS[l])) return ''
  const [goals, boxes, doors] = [s.of('x'), s.of('B'), s.of('D')]
  if (kind === 'puzzle') {
    if (goals.length > boxes.length) return `there are ${goals.length} places x and only ${boxes.length} boxes B`
    return solvable(s, hero, boxes, goals) === false ? 'the boxes can’t all be pushed to their places. Give them more room, or draw a simpler level' : ''
  }
  if (kind !== 'above') return ''
  const reach = s.reach(hero)
  const behind = (all: number[]) => all.some((at) => !reach.has(at))
  if (behind(s.of('K'))) return 'walls keep the hero from the key K. Open a way through them'
  if (doors.length ? !doors.some((d) => reach.has(d)) : behind(s.of('o'))) return `walls keep the hero from the ${doors.length ? 'door D' : 'coins o'}. Open a way through them`
  return ''
}
