// Things most small games need, as parts for `add([...])` and as short words.

import { isSolid, levelNow } from './level.js'
import { about, isReady, TILE } from './pictures.js'

/** Walks to and fro, and turns around at walls and before a hole. */
export const walks = (options) => toAndFro('walks', { speed: 70, ...options })
/** The same in the air: turns around at walls, or after a distance. */
export const flies = (options) => toAndFro('flies', { speed: 110, distance: 160, ...options })

function toAndFro(id, { speed, distance = 0 }) {
  let way = -1
  let start = null
  return {
    id,
    require: ['pos'],
    speed,
    update() {
      start ??= this.pos.x
      const half = (this.width ?? TILE) / 2
      const ahead = this.pos.x + way * (half + 2)
      const feet = this.pos.y + (this.height ?? TILE) / 2
      const hole = id === 'walks' && !isSolid(ahead, feet + 6) && isSolid(this.pos.x, feet + 6)
      const end = ahead < 0 || ahead > (levelNow()?.width ?? Infinity)
      const far = distance && Math.abs(this.pos.x - start) > distance && Math.sign(this.pos.x - start) === way
      if (isSolid(ahead, this.pos.y) || hole || end || far) way = -way
      this.pos.x += way * this.speed * window.dt()
      if ('flipX' in this) this.flipX = way > 0
    },
  }
}

/** A thin platform: whoever jumps comes through from below and stands on it. */
export function thin() {
  return {
    id: 'thin',
    require: ['area', 'body'],
    add() {
      this.onBeforePhysicsResolve((hit) => {
        const { target } = hit
        const feet = target.worldArea().bbox()
        const top = this.worldArea().bbox().pos.y
        if (target.vel.y < 0 || feet.pos.y + feet.height > top + 12 + target.vel.y * window.dt() * 1.5) hit.preventResolution()
      })
    },
  }
}

/** Floats up and down a little, like a coin that wants to be taken. */
export function floats(height = 6, speed = 3) {
  let from = null
  const late = Math.random() * 6
  return {
    id: 'floats',
    require: ['pos'],
    update() {
      from ??= this.pos.y
      this.pos.y = from + Math.sin(window.time() * speed + late) * height
    },
  }
}

const WHITE = [255, 255, 255]

/** The line at the top: `bar(() => [['heart', lives], ['coin', coins], 'Level 1'])`. */
export function bar(tell) {
  window.barNow = () => [tell()].flat().map((part) => [part].flat().join(' ')).join(', ')
  const size = 36
  let long = 0
  return window.add([
    window.fixed(), window.z(900), window.pos(20, 18), 'bar',
    {
      draw() {
        if (long) window.drawRect({ pos: window.vec2(-12, -8), width: long + 4, height: size + 16, radius: 12, color: window.rgb(16, 18, 32), opacity: 0.35 })
        let x = 0
        for (const part of [tell()].flat()) {
          const [name, value] = Array.isArray(part) ? part : [null, part]
          const p = name && about(name)
          if (p) {
            const wide = size * Math.min(1.4, p.size[0] / p.size[1])
            if (isReady(name)) window.drawSprite({ sprite: name, pos: window.vec2(x + wide / 2, size / 2), anchor: 'center', width: wide, height: (wide * p.size[1]) / p.size[0] })
            x += wide + 8
          }
          const words = `${name && !p ? `${name} ` : ''}${value}`
          const look = { text: words, size: 30, font: 'sans-serif' }
          window.drawText({ ...look, pos: window.vec2(x, 2), color: window.rgb(...WHITE) })
          x += window.formatText(look).width + 28
        }
        long = x
      },
    },
  ])
}

/** Big words over the game. Space, Enter, a click or a finger goes on. */
export function message(title, words = '', then = () => undefined) {
  const middle = window.center()
  const put = (text, size, y, opacity = 1) =>
    window.add([window.text(text, { size, font: 'sans-serif', align: 'center', width: window.width() - 120 }), window.pos(middle.x, middle.y + y), window.anchor('center'), window.color(...WHITE), window.opacity(opacity), window.fixed(), window.z(1001), 'message'])
  const back = window.add([window.rect(window.width(), window.height()), window.pos(0, 0), window.color(16, 18, 32), window.opacity(0.72), window.fixed(), window.z(1000), 'message'])
  const all = [back, put(title, 64, -50), put(words, 28, 40, 0.9)]
  let gone = false
  const on = () => {
    if (gone) return
    gone = true
    all.forEach((a) => a.destroy())
    keys.forEach((k) => k.cancel())
    then()
  }
  let keys = []
  // a key that is still down from playing is not meant for the message
  window.wait(0.4, () => {
    keys = [window.onKeyPress(['space', 'enter'], on), window.onMousePress(on), window.onTouchStart(on)]
  })
  return back
}

/** What somebody says, or a sign: a box at the bottom that goes by itself. The game goes on meanwhile. */
export function say(words, { seconds = 1.5 + String(words).length * 0.055 } = {}) {
  window.destroyAll('say')
  const [w, h] = [window.width(), window.height()]
  const box = window.add([window.pos(w / 2, h - 24), window.fixed(), window.z(950), window.timer(), 'say', {
    draw() {
      const text = { text: String(words), size: 24, font: 'sans-serif', width: w - 240, align: 'center', anchor: 'bot' }
      const { width, height } = window.formatText(text)
      window.drawRect({ width: Math.max(260, width + 48), height: height + 32, anchor: 'bot', radius: 12, color: window.rgb(16, 18, 32), opacity: 0.88, outline: { width: 3, color: window.rgb(...WHITE) } })
      window.drawText({ ...text, pos: window.vec2(0, -16), color: window.rgb(...WHITE) })
    },
  }])
  box.wait(seconds, () => box.destroy())
  return box
}

/** A handful of small bits that fly apart. */
export function burst(at, { color: [r, g, b] = [255, 214, 64], count = 10 } = {}) {
  for (let n = 0; n < count; n++) {
    const way = window.Vec2.fromAngle((360 / count) * n + Math.random() * 20)
    window.add([window.rect(8, 8), window.pos(at), window.anchor('center'), window.color(r, g, b), window.opacity(1), window.lifespan(0.35, { fade: 0.2 }), window.move(way, 140 + Math.random() * 120), window.z(500), 'burst'])
  }
}
