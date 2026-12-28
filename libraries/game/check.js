// What a model gets wrong most when it writes levels: a thing it explained but never put into a map, a level without a
// hero, a flag that nobody can reach, a box in a corner. Told when Prometheus tries the game, never to the person.

/* global LEVELS, SIGNS, GAME */
import { reached } from './jumps.js'
import { rowsOf } from './level.js'
import { pageWords, TILE } from './pictures.js'
import { solvable } from './pushes.js'

/** The signs of the ready games, which may stay when a map no longer uses them. */
const USUAL = {
  jump: '#ground =platform ocoin *gem sslime bbee ^spikes Tspring Fflag'.split(' '),
  explore: 'Wwall Ttree Ppine ~floor-water .floor-path *gem Kkey Hheart Ddoor Mman !sign sslime'.split(' '),
}
const GOAL = /^(?:flag|goal|exit|finish|door|portal|trophy|castle|gem|key|chest|princess)$/
/** Whoever has one of these goes other ways than a check could know. */
const OTHER_WAYS = /ladder|lift|elevator|moving|rope|swim|teleport|portal|fly|climb|jetpack|wings/i
const OPENS = /door|gate|crate|box|break|bush|bomb|stone|push|open|lock/i

/** Reads what the page wrote on top. Its names can only be seen by their own words. */
const levels = () => (typeof LEVELS === 'undefined' || !Array.isArray(LEVELS) ? [] : LEVELS).map((l) => (typeof l === 'string' ? l : l?.map)).filter(Boolean).map((m) => rowsOf(m).map(String))
const signs = () => (typeof SIGNS === 'undefined' ? null : SIGNS)
const numbers = () => (typeof GAME === 'undefined' ? {} : GAME)

const jumps = () => Number(numbers().gravity) > 0

/** What a sign stands for, without putting anything into the game. */
function kinds() {
  const all = {}
  for (const [sign, make] of Object.entries(signs() ?? {})) {
    let made = []
    try { made = [make({ x: 0, y: 0 })].flat(Infinity).filter(Boolean) } catch { /* it needs a game around it */ }
    const names = made.filter((p) => typeof p === 'string')
    const has = (id) => made.some((p) => p?.id === id)
    all[sign] = {
      picture: made.find((p) => p?.picture)?.picture, names,
      solid: made.some((p) => p?.id === 'body' && p.isStatic), thin: has('thin'),
      moves: ['walks', 'flies', 'floats'].some(has),
      is: (words) => names.some((n) => words.test(n)),
    }
  }
  return all
}

const nameOf = (kind, sign) => (kind.names.at(-1) ?? kind.picture ?? sign).replace(/-/g, ' ')
const place = (x, y) => `row ${y + 1} from the top, column ${x + 1}`
const all = (rows) => rows.flatMap((row, y) => [...row].map((sign, x) => ({ sign, x, y })))

/** What is wrong with the levels, in sentences for the model. */
export function problems() {
  const maps = levels()
  if (!maps.length) return []
  const known = kinds()
  return Object.keys(known).length ? [...missing(maps, known), ...maps.flatMap((rows, n) => stuck(rows, known, `Level ${n + 1}`))] : maps.flatMap((rows, n) => puzzle(rows, `Level ${n + 1}`))
}

function missing(maps, known) {
  const used = new Set(maps.flatMap((rows) => rows.join('')).join(''))
  const usual = jumps() ? USUAL.jump : USUAL.explore
  const out = Object.entries(known)
    .filter(([sign, kind]) => !used.has(sign) && !usual.some((u) => u === sign + kind.picture) && !kind.is(/^hero$/))
    .map(([sign, kind]) => `The sign "${sign}" (${nameOf(kind, sign)}) stands in no map of LEVELS, so it never appears in the game. Put it into the maps where it belongs.`)
  maps.forEach((rows, n) => {
    const strange = [...new Set(rows.join(''))].filter((s) => s !== ' ' && s !== '.' && !known[s])
    if (strange.length) out.push(`The map of level ${n + 1} has the sign ${strange.map((s) => `"${s}"`).join(', ')}, but SIGNS doesn't say what it is.`)
  })
  return out
}

function stuck(rows, known, name) {
  const things = all(rows).filter(({ sign }) => known[sign])
  const hero = things.find(({ sign }) => known[sign].is(/^(?:hero|player)$/))
  if (!hero) return Object.values(known).some((k) => k.is(/^(?:hero|player)$/)) ? [`${name} has no hero in its map. Put its sign in once.`] : []
  if (things.some(({ sign }) => known[sign].is(OTHER_WAYS) || (known[sign].solid && known[sign].moves))) return []
  const wide = Math.max(...rows.map((r) => r.length))
  const at = (x, y) => { const k = known[rows[y]?.[x]]; return k?.thin ? 'thin' : k?.solid && !k.is(OPENS) ? 'solid' : null }
  const goals = things.filter(({ sign }) => known[sign].is(GOAL))
  const lost = jumps() ? byJumping(rows, wide, at, hero, goals, known) : byWalking(rows, wide, at, hero, goals)
  // one word for each kind of thing is enough
  return Object.values(Object.groupBy(lost ?? [], (g) => g.sign)).map((of) => `${name}: the hero can't get to the ${nameOf(known[of[0].sign], of[0].sign)} in ${place(of[0].x, of[0].y)}${of.length > 1 ? `, nor to ${of.length - 1} more` : ''}. ${why()}`)
}

const jumper = () => {
  const { gravity, jumpPower: power, heroSpeed: speed, jumps = 1 } = numbers()
  return [gravity, power, speed].every((n) => Number(n) > 0) ? { gravity: gravity / TILE, power: power / TILE, speed: speed / TILE, jumps: Number(jumps) || 1 } : null
}
function why() {
  const j = jumper()
  if (!jumps() || !j) return 'Walls are all around it. Change the map.'
  const high = (j.power ** 2 / (2 * j.gravity)) * j.jumps
  return `A jump goes ${Math.floor(high)} tiles up and over a gap of ${Math.floor(((2 * j.power) / j.gravity) * j.speed * (j.jumps > 1 ? 1.6 : 1))} tiles at most, and the hero doesn't fit through a gap that is one tile high. Change the map.`
}

function byJumping(rows, wide, at, hero, goals, known) {
  const j = jumper()
  const now = window.get('hero')[0]
  const box = now?.worldArea?.().bbox()
  // a big one, or one of its own making, gets elsewhere
  if (!j || (box && box.width > TILE * 1.2)) return null
  const [half, tall] = box ? [box.width / 2 / TILE - 0.03, box.height / TILE - 0.08] : [0.3, 1]
  const spring = (x, y) => known[rows[y]?.[x]]?.is(/spring|trampoline|bounc/i) === true
  // whoever is right above or below it touches it, because pictures are higher than a tile
  const near = (there, { x, y }) => [[0, 0], [0, -1], [0, 1]].some(([dx, dy]) => there.has(`${x + dx},${y + dy}`))
  const there = reached({ at, wide, high: rows.length, start: hero, half, tall, spring, ...j, enough: (so) => goals.every((g) => near(so, g)) })
  return goals.filter((g) => !near(there, g))
}

function byWalking(rows, wide, at, hero, goals) {
  const there = new Set([`${hero.x},${hero.y}`])
  const next = [hero]
  while (next.length) {
    const { x, y } = next.pop()
    for (const [dx, dy] of [[1, 0], [-1, 0], [0, 1], [0, -1]]) {
      const [nx, ny] = [x + dx, y + dy]
      if (nx < 0 || ny < 0 || nx >= wide || ny >= rows.length || there.has(`${nx},${ny}`)) continue
      there.add(`${nx},${ny}`)
      if (at(nx, ny) !== 'solid') next.push({ x: nx, y: ny })
    }
  }
  return goals.filter(({ x, y }) => !there.has(`${x},${y}`))
}

/** The one with boxes says what its signs are inside of the scene. */
function puzzle(rows, name) {
  if (!window.get('box').length || !window.get('target').length || !/boxes\.every/.test(pageWords())) return []
  const find = (signs) => all(rows).filter(({ sign }) => signs.includes(sign)).map(({ x, y }) => [x, y])
  const [hero] = find('@')
  if (!hero) return [`${name} has no hero (@) in its map.`]
  const [boxes, targets] = [find('bB'), find('xB')]
  if (!boxes.length) return [`${name} has no box (b) in its map.`]
  if (boxes.length > targets.length) return [`${name} has ${boxes.length} boxes but only ${targets.length} targets (x). There must be a target for each box.`]
  const walls = (x, y) => [' ', 'W', undefined].includes(rows[y]?.[x])
  return solvable({ walls, hero, boxes, targets }) === false ? [`${name} can't be solved: whatever way one pushes, a box never gets to a target. A box in a corner can't be moved, and one along a wall only goes along that wall. Keep boxes away from walls and change the map.`] : []
}

