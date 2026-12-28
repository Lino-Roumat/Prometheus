// The pictures that come with the kit, by name. The same names are there in both looks, so a game changes its
// look with one word. A picture that only one look has is taken from the other one. Those made of pixels were made
// six times bigger with hard edges, so that they stay sharp on every screen.

import { drawEmoji, isEmoji, isFile, shortName } from './own.js'
import { trouble } from './trouble.js'

/** How wide a tile is on the screen of a game. */
export const TILE = 64
const SPEED = 7

const all = () => window.GAME_PICTURES ?? {}
let look = 'cartoon'
let load = null
let own = null
const ready = new Set()

export function useLook(name, loadSprite, sprite) {
  look = name === 'pixel' ? 'pixel' : 'cartoon'
  load = loadSprite
  own = sprite
  ready.clear()
}

/** What the kit knows about a picture: how big it is in tiles, where it sits in one, and how it moves. */
export function about(name) {
  const p = all()[name]
  if (!p) return isEmoji(name) ? drawEmoji(name, look) : null
  const from = p[look] ? look : look === 'pixel' ? 'cartoon' : 'pixel'
  return p[from] ? { ...p[from], from } : null
}

export const pictureNames = () => Object.keys(all())

const movesOf = ({ moves = {} }) =>
  Object.fromEntries(Object.entries(moves).map(([name, frames]) => [name, frames.length > 1 ? { frames, loop: true, speed: SPEED } : frames[0]]))

/** Where each move's picture is, a hair inside its edges, so that nothing of its neighbour shows. */
const framesOf = ({ frames = 1 }) => Array.from({ length: frames }, (_, n) => window.quad((n + 0.004) / frames, 0.004, 0.992 / frames, 0.992))

export function getReady(name) {
  const p = about(name)
  if (!p || ready.has(name)) return
  ready.add(name)
  load(name, p.src, { singular: true, frames: framesOf(p), anims: movesOf(p) })
}

/** What the scripts of the page say, without the kit itself and what Prometheus puts in front of a page. */
export const pageWords = () => [...document.scripts].map((s) => s.textContent).filter((words) => !/GAME_PICTURES|__prometheus/.test(words)).join('\n')

/** Every picture that the page writes down is there from the start, so nothing blinks. */
export function getReadyAll() {
  const words = pageWords()
  for (const name of pictureNames()) if (new RegExp(`['"\`]${name.replace('background-', '')}['"\`]`).test(words)) getReady(name)
}

/** Whether it can be drawn already. */
export function isReady(name) {
  getReady(name)
  return window.getSprite(name)?.loaded === true
}

/** Kaplay's `sprite`, for the names of the kit too. Their size is counted in tiles: `sprite('hero', { size: 2 })`. */
export function sprite(name, options = {}) {
  if (typeof name === 'string' && isFile(name)) return ofPerson(name, options)
  const p = typeof name === 'string' ? about(name) : null
  if (!p) {
    if (typeof name === 'string' && !window.getSprite(name)) return missing(name)
    return own(name, options)
  }
  getReady(name)
  const { size = 1, ...more } = options
  const [w, h] = p.size
  // a whole tile is a hair bigger, so that no line shows between two
  const seam = w === 1 && h === 1 ? 0.6 : 0
  const comp = own(name, { width: w * TILE * size + seam, height: h * TILE * size + seam, ...more })
  const { play } = comp
  // a move that a picture does not have changes nothing, and one that runs already goes on
  comp.play = function (move, how) {
    if (p.moves?.[move] && this.curAnim?.() !== move) play.call(this, move, how)
  }
  return Object.assign(comp, { picture: name, size })
}

/** A picture of the person: a tile high, and as wide as that makes it. */
function ofPerson(name, { size = 1, ...more }) {
  if (!ready.has(name)) load(name, name)
  ready.add(name)
  return Object.assign(own(name, { height: TILE * size, ...more }), { picture: shortName(name), size, play: () => undefined })
}

/** A box with the name on it, so that the game goes on. */
function missing(name) {
  const word = name.split('-')[0]
  const near = pictureNames().filter((n) => n.startsWith(word.slice(0, 3)))
  trouble(`There is no picture "${name}". Take an emoji instead, such as '🦊', or one of these. ${near.length ? `Close to it: ${near.join(', ')}. ` : ''}All: ${pictureNames().join(', ')}`)
  return Object.assign(window.rect(TILE, TILE, { radius: 8 }), { picture: name, size: 1, play: () => undefined, curAnim: () => undefined, frame: 0, flipX: false })
}
