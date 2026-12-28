// Other ways to play than a keyboard. Every game of the kit listens to keys, so a controller and the buttons on a
// phone's screen press keys. That way a game that only knows the arrow keys works everywhere.

const KEYS = { ArrowLeft: 37, ArrowUp: 38, ArrowRight: 39, ArrowDown: 40, Space: 32, Enter: 13, KeyX: 88, KeyZ: 90, KeyE: 69 }
const NAMES = { Space: ' ', KeyX: 'x', KeyZ: 'z', KeyE: 'e' }
const down = new Set()

function key(code, on) {
  if (down.has(code) === on) return
  if (on) down.add(code)
  else down.delete(code)
  const canvas = document.querySelector('canvas') ?? document.body
  canvas.dispatchEvent(new KeyboardEvent(on ? 'keydown' : 'keyup', { key: NAMES[code] ?? code, code, keyCode: KEYS[code], which: KEYS[code], bubbles: true, cancelable: true }))
}

// the usual places of the buttons on a controller: A, B, X, Y, start, and the cross
const BUTTONS = { 0: 'Space', 1: 'KeyX', 2: 'KeyX', 3: 'KeyE', 9: 'Enter', 12: 'ArrowUp', 13: 'ArrowDown', 14: 'ArrowLeft', 15: 'ArrowRight' }

/** Asked for every picture of the game. */
export function controller() {
  const pads = [...(navigator.getGamepads?.() ?? [])].filter(Boolean)
  if (!pads.length) return
  const now = new Set()
  for (const pad of pads) {
    pad.buttons.forEach((b, n) => b.pressed && BUTTONS[n] && now.add(BUTTONS[n]))
    const [x = 0, y = 0] = pad.axes
    if (x < -0.4) now.add('ArrowLeft')
    if (x > 0.4) now.add('ArrowRight')
    if (y < -0.5) now.add('ArrowUp')
    if (y > 0.5) now.add('ArrowDown')
  }
  for (const code of new Set(Object.values(BUTTONS))) if (now.has(code) || held.has(code)) key(code, now.has(code))
  held = now
}
let held = new Set()

const BUTTON = 'position:absolute;display:grid;place-items:center;border-radius:50%;background:rgba(255,255,255,.22);border:2px solid rgba(255,255,255,.5);color:#fff;font:600 20px system-ui,sans-serif;touch-action:none;user-select:none;-webkit-user-select:none'

/** Buttons on the screen, once a finger touches it. The left ones follow a finger that slides over them. */
export function touchButtons({ up = false, down: low = false, buttons = ['Space'] } = {}) {
  let there = false
  const show = () => {
    if (there) return
    there = true
    const pad = document.createElement('div')
    pad.style.cssText = 'position:fixed;inset:auto 0 0 0;height:190px;pointer-events:none;z-index:10'
    const size = 62
    const all = [['ArrowLeft', '◀', { left: 14, bottom: 54 }], ['ArrowRight', '▶', { left: 14 + size * 2 - 8, bottom: 54 }]]
    if (up) all.push(['ArrowUp', '▲', { left: 14 + size - 4, bottom: 54 + size - 14 }])
    if (low) all.push(['ArrowDown', '▼', { left: 14 + size - 4, bottom: 54 - size + 14 }])
    buttons.forEach((code, n) => all.push([code, code === 'Space' ? '●' : (NAMES[code] ?? code).toUpperCase(), { right: 18 + n * (size + 14), bottom: 40 + n * 26 }]))
    const made = all.map(([code, sign, at]) => {
      const b = document.createElement('div')
      b.textContent = sign
      b.style.cssText = `${BUTTON};width:${size}px;height:${size}px;${Object.entries(at).map(([k, v]) => `${k}:${v}px`).join(';')}`
      pad.append(b)
      return [code, b]
    })
    document.body.append(pad)
    const press = (e) => {
      const fingers = [...e.touches].map((f) => [f.clientX, f.clientY])
      for (const [code, b] of made) {
        const r = b.getBoundingClientRect()
        const on = fingers.some(([x, y]) => Math.hypot(x - r.x - r.width / 2, y - r.y - r.height / 2) < r.width * 0.72)
        b.style.background = on ? 'rgba(255,255,255,.55)' : 'rgba(255,255,255,.22)'
        key(code, on)
      }
    }
    for (const name of ['touchstart', 'touchmove', 'touchend', 'touchcancel']) addEventListener(name, press, { passive: true })
  }
  if (matchMedia('(pointer: coarse)').matches) show()
  else addEventListener('touchstart', show, { once: true, passive: true })
}
