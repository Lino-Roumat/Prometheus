// Levels written as text: every sign stands for a tile.

import { about, isReady, TILE } from './pictures.js'
import { trouble } from './trouble.js'

let now = null
/** Pictures that show another side when the same one is above them, such as earth under grass. */
const inside = (name) => about(name)?.moves?.inside?.[0]

export const rowsOf = (map) => (typeof map === 'string' ? map.replace(/^\s*\n|\n\s*$/g, '').split('\n') : [...map])
const has = (parts, id) => parts.find((p) => p?.id === id)

/** Puts the things of a map in their places. `signs` says for each sign what it is: `'#': () => [sprite('ground'), ...]`.
    `floor` is a picture that lies under all of it, for a game that is seen from above. */
export function level(map, signs, { floor } = {}) {
  const rows = rowsOf(map)
  const wide = Math.max(1, ...rows.map((r) => r.length))
  const names = rows.map(() => [])
  const solid = rows.map(() => [])
  const unknown = new Set()
  now = { rows, wide, solid, width: wide * TILE, height: rows.length * TILE }
  if (floor) window.add([window.pos(0, 0), window.z(-10), 'floor', { draw: () => tiles(floor, now) }])
  rows.forEach((row, y) => [...row].forEach((sign, x) => {
    if (sign === ' ') return
    const make = signs[sign]
    if (!make) return sign === '.' ? undefined : unknown.add(sign)
    const made = [make({ x, y })].flat().filter(Boolean)
    // several things in one place: a list of lists
    const all = Array.isArray(made[0]) ? made : [made]
    all.forEach((parts) => putDown(parts.flat(Infinity).filter(Boolean), x, y))
  }))
  function putDown(parts, x, y) {
    const name = has(parts, 'sprite')?.picture
    names[y][x] = name
    solid[y][x] = has(parts, 'body')?.isStatic === true
    const thing = window.add([...(has(parts, 'pos') ? [] : [window.pos(place(x, y, name, has(parts, 'sprite')?.size))]), ...(has(parts, 'anchor') ? [] : [window.anchor('center')]), ...parts])
    thing.sign = { sign: rows[y][x], x, y }
    if (name && names[y - 1]?.[x] === name && inside(name) !== undefined) thing.frame = inside(name)
  }
  if (unknown.size) trouble(`The map has the sign ${[...unknown].map((s) => `"${s}"`).join(', ')}, but nothing says what it is.`)
  // a low level stands on the bottom of the screen, also when nothing is followed
  cameraFollows(null)
  return { width: now.width, height: now.height, rows }
}

/** Only what the camera sees. */
function tiles(name, { width, height }) {
  if (!isReady(name)) return
  const from = window.toWorld(window.vec2(0, 0))
  const to = window.toWorld(window.vec2(window.width(), window.height()))
  const first = (at) => Math.max(0, Math.floor(at / TILE)) * TILE
  // a hair wider, so that no line shows between two
  for (let y = first(from.y); y < Math.min(height, to.y); y += TILE) for (let x = first(from.x); x < Math.min(width, to.x); x += TILE) window.drawSprite({ sprite: name, pos: window.vec2(x, y), width: TILE + 0.5, height: TILE + 0.5 })
}

/** The middle of a tile, or of a picture that stands on its ground. */
function place(x, y, name, size = 1) {
  const [dx, dy] = about(name)?.at ?? [0, 0]
  // a bigger one stands on the same ground
  return window.vec2((x + 0.5 + dx * size) * TILE, (y + 0.5 + (dy - 0.5) * size + 0.5) * TILE)
}

export const levelNow = () => now

/** Whether a wall or ground is there, in a place of the level. */
export function isSolid(x, y) {
  return now?.solid[Math.floor(y / TILE)]?.[Math.floor(x / TILE)] === true
}

/** The camera goes with something and never looks past the ends of the level. */
export function cameraFollows(thing, { ahead = 0 } = {}) {
  const look = () => {
    if (!now) return
    const [w, h] = [window.width(), window.height()]
    const { x, y: down } = thing?.pos ?? { x: w / 2, y: h / 2 }
    const within = (at, all, seen) => (all <= seen ? all / 2 : Math.min(all - seen / 2, Math.max(seen / 2, at)))
    // a low level stands on the bottom of the screen
    const y = now.height <= h ? now.height - h / 2 : within(down, now.height, h)
    window.camPos(within(x + ahead, now.width, w), y)
  }
  look()
  thing?.onUpdate(look)
}
