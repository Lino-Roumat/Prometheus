/* game-map.js — six connected rooms with open stairs. Coordinates are [x,y].
   const floor = GameMap.create(42)
   GameMap.reachable(floor.rows, floor.start, floor.exit, '#E')
   Use your own rectangular strings too. Only characters in the last argument
   (default '#') block movement. S=start, >=exit, *=item, E=enemy.
*/
;(() => {
  function reachable(rows, from, to, walls = '#') {
    const point = p => Array.isArray(p) && p.length === 2 && Number.isInteger(p[0]) && Number.isInteger(p[1])
    if (!Array.isArray(rows) || !rows.length || !rows[0]?.length ||
        !Array.from(rows).every(r => typeof r === 'string' && r.length === rows[0].length) ||
        !point(from) || !point(to) || typeof walls !== 'string')
      throw Error("GameMap.reachable(['S.>'], [0,0], [2,0], '#') needs equal rows and two [x,y] pairs")
    const queue = [], seen = new Set()
    function visit(x, y) {
      const tile = rows[y]?.[x], id = y * rows[0].length + x
      if (tile && !walls.includes(tile) && !seen.has(id)) {
        seen.add(id)
        queue.push([x, y])
      }
    }
    visit(...from)
    for (const [x, y] of queue) {
      if (x === to[0] && y === to[1]) return true
      visit(x + 1, y)
      visit(x - 1, y)
      visit(x, y + 1)
      visit(x, y - 1)
    }
    return false
  }

  function create(seed) {
    if (!Number.isSafeInteger(seed)) throw Error('GameMap.create(42) needs an integer seed')
    let state = seed >>> 0
    function roll(n) {
      state = (Math.imul(state, 1664525) + 1013904223) >>> 0
      return Math.floor(state / 4294967296 * n)
    }
    const grid = Array.from({ length: 19 }, () => Array(31).fill('#'))
    const rooms = [], items = [], enemies = []
    // A winding path joins room centres. Spawns sit off its axes, with
    // floor on every side, so even immovable enemies leave a way through.
    for (const col of [0, 1, 2, 2, 1, 0]) {
      const x = 5 + col * 10 + roll(3) - 1
      const y = 5 + (rooms.length >= 3 ? 9 : 0) + roll(2) - 1
      const w = 2 + roll(2), h = 2 + roll(2)
      for (let j = y - h; j <= y + h; j++) grid[j].fill('.', x - w, x + w + 1)
      if (rooms.length) {
        let [a, b] = rooms.at(-1)
        while (a !== x) { a += Math.sign(x - a); grid[b][a] = '.' }
        while (b !== y) { b += Math.sign(y - b); grid[b][a] = '.' }
      }
      rooms.push([x, y])
    }
    const start = rooms[0], exit = rooms.at(-1)
    const mark = ([x, y], tile) => { grid[y][x] = tile }
    mark(start, 'S')
    mark(exit, '>')
    for (const [x, y] of rooms.slice(1, -1)) {
      const sign = roll(2) ? 1 : -1
      items.push([x - sign, y])
      enemies.push([x + sign, y + (roll(2) ? 1 : -1)])
      mark(items.at(-1), '*')
      mark(enemies.at(-1), 'E')
    }
    return { rows: grid.map(row => row.join('')), start, exit, items, enemies }
  }
  globalThis.GameMap = { create, reachable }
})()
