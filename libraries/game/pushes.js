// Whether a puzzle with boxes to push can be solved at all.

const AROUND = [[1, 0], [-1, 0], [0, 1], [0, -1]]

/** True, false, or null when it would take too long to know. `walls(x, y)` also says yes outside of the map. */
export function solvable({ walls, hero, boxes, targets, most = 60_000 }) {
  const key = (x, y) => y * 1000 + x
  const goal = new Set(targets.map(([x, y]) => key(x, y)))
  if (boxes.length > goal.size) return false
  // a box on one of these can still get to a target
  const alive = new Set(goal)
  const from = targets.map(([x, y]) => [x, y])
  while (from.length) {
    const [x, y] = from.pop()
    for (const [dx, dy] of AROUND) {
      const [bx, by] = [x - dx, y - dy]
      if (alive.has(key(bx, by)) || walls(bx, by) || walls(bx - dx, by - dy)) continue
      alive.add(key(bx, by))
      from.push([bx, by])
    }
  }
  /** Where the hero can walk, and the first of those places, which stands for all of them. */
  function walk([hx, hy], there) {
    const seen = new Set([key(hx, hy)])
    const next = [[hx, hy]]
    while (next.length) {
      const [x, y] = next.pop()
      for (const [dx, dy] of AROUND) {
        const k = key(x + dx, y + dy)
        if (seen.has(k) || there.has(k) || walls(x + dx, y + dy)) continue
        seen.add(k)
        next.push([x + dx, y + dy])
      }
    }
    return seen
  }
  const start = { hero, boxes: boxes.map(([x, y]) => key(x, y)).sort((a, b) => a - b) }
  if (start.boxes.some((b) => !alive.has(b))) return false
  const seen = new Set()
  let states = [start]
  while (states.length) {
    const later = []
    for (const now of states) {
      const there = new Set(now.boxes)
      if (now.boxes.every((b) => goal.has(b))) return true
      const area = walk(now.hero, there)
      const name = `${Math.min(...area)}|${now.boxes.join()}`
      if (seen.has(name)) continue
      seen.add(name)
      if (seen.size > most) return null
      for (const b of now.boxes) for (const [dx, dy] of AROUND) {
        const [x, y] = [b % 1000, Math.floor(b / 1000)]
        const to = key(x + dx, y + dy)
        if (!area.has(key(x - dx, y - dy)) || there.has(to) || !alive.has(to)) continue
        later.push({ hero: [x, y], boxes: now.boxes.map((o) => (o === b ? to : o)).sort((p, q) => p - q) })
      }
    }
    states = later
  }
  return false
}
