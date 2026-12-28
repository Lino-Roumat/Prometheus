// What is far behind the game. It moves slower than the game, and stays when a level ends.

import { about, isReady } from './pictures.js'
import { trouble } from './trouble.js'

const DRAWN = ['night', 'space']
const names = () => [...new Set(Object.keys(window.GAME_PICTURES ?? {}).filter((n) => n.startsWith('background-')).map((n) => n.slice(11)).concat(DRAWN))]
let now = null
let shown = null

const STARS = Array.from({ length: 90 }, (_, n) => ({ x: (n * 397.13) % 1, y: (n * 0.6180339) % 1, deep: 0.05 + ((n * 7) % 5) * 0.05 })).map((s, n) => ({ ...s, x: ((n * 73856093) % 1000) / 1000 }))

export function useBackground(name) {
  if (!names().includes(name)) return trouble(`There is no background "${name}". There are: ${names().join(', ')}`)
  now = name
  if (shown?.exists()) return
  shown = window.add([window.fixed(), window.z(-1000), window.stay(), 'background', { draw }])
}

function draw() {
  const [w, h] = [window.width(), window.height()]
  const at = window.camPos()
  const night = now === 'night'
  if (now === 'space' || night) {
    window.drawRect({ width: w, height: h, color: night ? window.rgb(24, 28, 66) : window.rgb(13, 13, 30) })
    for (const s of STARS) {
      const way = now === 'space' ? window.time() * 30 * s.deep * 4 : 0
      const y = (s.y * h - at.y * s.deep + way) % h
      window.drawCircle({ pos: window.vec2((((s.x * w - at.x * s.deep) % w) + w) % w, (y + h) % h), radius: 1 + s.deep * 5, color: window.rgb(200, 210, 255), opacity: 0.35 + s.deep * 2 })
    }
    if (!night) return
  }
  const name = `background-${night ? 'hills' : now}`
  const p = about(name)
  if (!p || !isReady(name)) return
  const wide = h * p.size[0]
  const far = at.x * 0.3
  // every second one is turned around, so that no edge shows where two meet
  for (let n = Math.floor(far / wide); n * wide - far < w; n++) {
    const look = night ? { pos: window.vec2(n * wide - far, h * 0.18), color: window.rgb(60, 70, 130), opacity: 0.55 } : { pos: window.vec2(n * wide - far, 0) }
    window.drawSprite({ sprite: name, width: wide + 1, height: h, flipX: n % 2 !== 0, ...look })
  }
}
