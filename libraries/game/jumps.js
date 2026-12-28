// Where a hero that runs and jumps can get to in a level. It jumps from every place it can stand on, in many ways, with
// the numbers of the game. When in doubt it gets there: only a level that surely can't be won is worth a word.

const STEP = 1 / 60
const LONGEST = 240
const WAYS = [-1, 0, 1]
const TURNS = [6, 12, 20, 30, 42]
/** When the second jump in the air begins. */
const AGAIN = [14, 23, 40]

/** `at(x, y)` says what a tile is: 'solid', 'thin' or nothing. Lengths are in tiles, and so are speeds. */
export function reached({ at, wide, high, start, half, tall, speed, gravity, power, jumps, spring = () => false, enough = () => false }) {
  const touched = new Set()
  const stood = new Set()
  const waiting = []
  const key = (x, y) => `${x},${y}`
  const solid = (x, y) => x >= 0 && x < wide && at(x, y) === 'solid'
  const holds = (x, y) => x >= 0 && x < wide && (at(x, y) === 'solid' || at(x, y) === 'thin')
  const columns = (x) => [Math.floor(x - half + 0.001), Math.floor(x + half - 0.001)]
  const between = ([a, b], ask) => { for (let c = a; c <= b; c++) if (ask(c)) return true; return false }
  /** Whether the body fits there, with its feet at y. */
  const fits = (x, y) => { for (let r = Math.floor(y - tall + 0.001); r <= Math.floor(y - 0.001); r++) if (between(columns(x), (c) => solid(c, r))) return false; return true }

  function stand(x, y) {
    if (stood.has(key(x, y))) return
    stood.add(key(x, y))
    waiting.push([x, y])
  }
  const land = (x, y) => { const [a, b] = columns(x); for (let c = a; c <= b; c++) if (holds(c, y)) stand(c, y) }

  /** Goes through the air until it stands or falls out of the level. */
  function fly(x, y, up, first, then, turn, again) {
    let left = up > 0 ? jumps - 1 : Math.max(0, jumps - 1)
    let v = -up
    for (let n = 0; n < LONGEST; n++) {
      if (n === again && left > 0) { left -= 1; v = -power }
      const way = n < turn ? first : then
      const x2 = Math.min(wide - half, Math.max(half, x + way * speed * STEP))
      if (fits(x2, y)) x = x2
      v += gravity * STEP
      const y2 = y + v * STEP
      if (v < 0) { if (fits(x, y2)) y = y2; else v = 0 }
      else {
        const floor = Math.floor(y2)
        if (floor > Math.floor(y - 0.001) && between(columns(x), (c) => holds(c, floor)) && y <= floor + 0.001) {
          const down = columns(x).find((c) => spring(c, floor - 1))
          if (down === undefined) return land(x, floor)
          y = floor; v = -power * 1.5
          touch(x, y)
          continue
        }
        if (!fits(x, y2)) return land(x, floor)
        y = y2
      }
      touch(x, y)
      if (y - tall > high) return
    }
  }
  function touch(x, y) {
    // a hair wider, like the pictures
    const [a, b] = columns(x)
    for (let c = a; c <= b; c++) for (let r = Math.floor(y - tall); r <= Math.floor(y - 0.001); r++) touched.add(key(c, r))
  }

  // down from where it begins
  fly(start.x + 0.5, start.y + 1, 0, 0, 0, 0, -1)
  const twice = jumps > 1 ? [-1, ...AGAIN] : [-1]
  while (waiting.length && !enough(touched)) {
    const [c, floor] = waiting.pop()
    // over the edge as far as it can stand, where the ground ends
    const edges = [[c - 1, c - half * 0.8], [c + 1, c + 1 + half * 0.8]].filter(([beside]) => !holds(beside, floor)).map(([, x]) => x)
    for (const x of [c + 0.5, ...edges]) {
      if (x < half || x > wide - half || !fits(x, floor)) continue
      touch(x, floor)
      const power0 = between(columns(x), (col) => spring(col, floor - 1)) ? [power, power * 1.5] : [power]
      for (const way of [-1, 1]) {
        const next = c + way
        if (fits(next + 0.5, floor) && holds(next, floor)) stand(next, floor)
        else for (const turn of [LONGEST, 3, 10]) fly(x, floor, 0, way, 0, turn, -1)
      }
      for (const up of power0) for (const first of WAYS) for (const then of WAYS) for (const turn of first === then ? [0] : TURNS) for (const again of twice) fly(x, floor, up, first, then, turn, again)
    }
  }
  return touched
}
