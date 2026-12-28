// What is where in a game. Prometheus asks when the person points at something, so that the model hears "the bee" and
// where it comes from, instead of a place in a picture. The model asks with `look()` when it tries the game itself.

import { levelNow } from './level.js'

const tagsOf = (o) => (o.tags ?? []).filter((t) => t !== '*' && t !== o.picture)
const nameOf = (o) => o.picture ?? tagsOf(o)[0] ?? (typeof o.text === 'string' ? 'text' : 'thing')
const all = () => window.get('*', { recursive: true })
/** Which part of the frame the game is drawn on, because it keeps its shape in a frame of another one. */
function shown() {
  const r = document.querySelector('canvas').getBoundingClientRect()
  const by = Math.min(r.width / window.width(), r.height / window.height())
  return { by, x: r.x + (r.width - window.width() * by) / 2, y: r.y + (r.height - window.height() * by) / 2 }
}

/** How big it is, in the units of the game, from its left top corner. */
function boxOf(o) {
  if (!o.pos || !(o.width > 0) || !(o.height > 0)) return null
  const [x, y] = { center: [0.5, 0.5], top: [0.5, 0], bot: [0.5, 1], left: [0, 0.5], right: [1, 0.5], topleft: [0, 0], topright: [1, 0], botleft: [0, 1], botright: [1, 1] }[o.anchor ?? 'topleft'] ?? [0, 0]
  const at = o.fixed ? o.pos : window.toScreen(o.worldPos?.() ?? o.pos)
  const by = (o.fixed ? 1 : window.camScale().x) * (o.scale?.x ?? 1)
  return { x: at.x - o.width * by * x, y: at.y - o.height * by * y, w: o.width * by, h: o.height * by }
}

/** Where in the text of the level it stands now. */
function inMap(o) {
  const level = levelNow()
  if (!level || !o.sign) return ''
  const { sign, x, y } = o.sign
  const row = level.rows[y] ?? ''
  return ` It is the sign "${sign}" of the map, in its row ${y + 1} from the top, column ${x + 1}: "${row.slice(Math.max(0, x - 12), x + 13)}".`
}

export function thingAt(clientX, clientY) {
  const { by, x, y } = shown()
  const [px, py] = [(clientX - x) / by, (clientY - y) / by]
  const found = all().map((o) => [o, boxOf(o)]).filter(([o, b]) => b && !tagsOf(o).some((t) => /^(?:background|floor|burst|bar|say)$/.test(t)) && px >= b.x - 4 && px <= b.x + b.w + 4 && py >= b.y - 4 && py <= b.y + b.h + 4)
  if (!found.length) return null
  // what lies on top, and of those the smallest
  const [o, b] = found.sort(([m, p], [n, q]) => (n.z ?? 0) - (m.z ?? 0) || p.w * p.h - q.w * q.h)[0]
  const tags = tagsOf(o)
  const like = all().filter((other) => nameOf(other) === nameOf(o)).length
  const words = `${o.picture ? `sprite "${o.picture}"` : nameOf(o)}${tags.length ? `, tags ${tags.join(', ')}` : ''}${like > 1 ? `, one of ${like} like it` : ''}.${inMap(o)}`
  return { name: nameOf(o).replace(/-/g, ' '), words, box: [b.x * by + x, b.y * by + y, b.w * by, b.h * by].map(Math.round) }
}

/** The game in words, for a model that tries it: what is there, and where. */
export function look() {
  const counts = {}
  for (const o of all()) if (o.picture) counts[o.picture] = (counts[o.picture] ?? 0) + 1
  const hero = window.get('hero')[0] ?? window.get('player')[0] ?? window.get('ship')[0]
  const said = window.get('message').map((m) => m.text).filter(Boolean)
  return {
    things: counts,
    ...(hero && { hero: { x: Math.round(hero.pos.x), y: Math.round(hero.pos.y), ...(hero.isGrounded && { onGround: hero.isGrounded() }) } }),
    ...(window.barNow?.() && { bar: window.barNow() }),
    ...(said.length && { message: said.join(' · ') }),
  }
}
