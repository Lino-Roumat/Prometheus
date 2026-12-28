// Buttons on a touch screen for a game that only listens to a keyboard. While one is held it does what a held key does,
// so nothing else in the game has to change: `touchKeys('ArrowLeft', 'ArrowRight', 'Space', { Space: 'Jump' })`.

const SAME: Record<string, string> = { space: ' ', spacebar: ' ', left: 'ArrowLeft', right: 'ArrowRight', up: 'ArrowUp', down: 'ArrowDown', esc: 'Escape' }
const NUMBERS: Record<string, number> = { ArrowLeft: 37, ArrowUp: 38, ArrowRight: 39, ArrowDown: 40, ' ': 32, Enter: 13, Escape: 27, Shift: 16, Tab: 9 }
const CODES: Record<string, string> = { ' ': 'Space', Shift: 'ShiftLeft' }
/** Where the ways stand in their cross, and what is on them. */
const WAYS: Record<string, [area: string, sign: string]> = {
  ArrowUp: ['up', '▲'], ArrowLeft: ['left', '◀'], ArrowRight: ['right', '▶'], ArrowDown: ['down', '▼'],
  w: ['up', '▲'], a: ['left', '◀'], d: ['right', '▶'], s: ['down', '▼'],
}
const SIGNS: Record<string, string> = { ' ': '●', Enter: '⏎', Escape: '✕', Shift: '⇧' }
/** A held key is pressed again and again: the first time after this long, then this often, in milliseconds. */
const [FIRST, NEXT] = [350, 110]

const STYLE = `
.touch-keys{position:fixed;inset:auto 0 0;z-index:99;display:flex;justify-content:space-between;align-items:flex-end;padding:0 14px max(14px,env(safe-area-inset-bottom));pointer-events:none;user-select:none;-webkit-user-select:none}
.touch-keys>div{display:flex;flex-wrap:wrap-reverse;justify-content:flex-end;gap:10px;max-width:50%}
.touch-keys>.touch-ways{display:grid;flex:none;grid-template-areas:". up ." "left . right" ". down .";gap:0;max-width:none}
.touch-ways.touch-flat{grid-template-areas:"left right";gap:10px}
.touch-keys button{all:unset;box-sizing:border-box;min-width:58px;height:58px;padding:0 10px;border-radius:29px;text-align:center;font:600 18px/58px system-ui,sans-serif;color:#fff;background:rgb(40 40 52/.72);box-shadow:inset 0 0 0 2px rgb(255 255 255/.28);pointer-events:auto;touch-action:none;-webkit-tap-highlight-color:transparent}
.touch-keys button.held{background:rgb(255 212 59/.9);color:#16161d}`

const keyOf = (name: string) => SAME[name.toLowerCase()] ?? name.replace(/^(?:Key([A-Z])|Digit(\d))$/, (_, letter, digit) => letter?.toLowerCase() ?? digit)

function press(key: string, kind: 'keydown' | 'keyup', repeat = false) {
  const code = CODES[key] ?? (/^[a-z]$/i.test(key) ? `Key${key.toUpperCase()}` : /^\d$/.test(key) ? `Digit${key}` : key)
  const number = NUMBERS[key] ?? key.toUpperCase().charCodeAt(0)
  const event = new KeyboardEvent(kind, { key, code, repeat, bubbles: true, cancelable: true })
  // older games ask for its number
  for (const name of ['keyCode', 'which']) Object.defineProperty(event, name, { get: () => number })
  const at = document.activeElement ?? document.body
  at.dispatchEvent(event)
}

function button(key: string, label?: string): HTMLButtonElement {
  const made = document.createElement('button')
  const way = WAYS[key]
  made.type = 'button'
  made.textContent = label ?? way?.[1] ?? SIGNS[key] ?? key.toUpperCase()
  made.setAttribute('aria-label', label ?? (way?.[0] ?? (key === ' ' ? 'Space' : key)))
  let timer = 0
  const again = (after: number) => {
    timer = window.setTimeout(() => { press(key, 'keydown', true); again(NEXT) }, after)
  }
  made.onpointerdown = (e) => {
    e.preventDefault()
    if (timer) return
    made.setPointerCapture(e.pointerId)
    made.classList.add('held')
    press(key, 'keydown')
    again(FIRST)
  }
  made.onpointerup = made.onpointercancel = () => {
    if (!timer) return
    clearTimeout(timer)
    timer = 0
    made.classList.remove('held')
    press(key, 'keyup')
  }
  made.oncontextmenu = (e) => e.preventDefault()
  return made
}

/** A drawing that is wider than the phone becomes as wide as the phone. */
function fit() {
  for (const canvas of document.querySelectorAll('canvas')) if (canvas.getBoundingClientRect().width > innerWidth + 1) Object.assign(canvas.style, { maxWidth: '100vw', height: 'auto' })
}

function show(keys: string[], labels: Record<string, string>) {
  if (document.querySelector('.touch-keys')) return
  const style = document.createElement('style')
  style.textContent = STYLE
  const [ways, others, all] = ['div', 'div', 'div'].map((kind) => document.createElement(kind)) as [HTMLElement, HTMLElement, HTMLElement]
  const arrows = keys.some((k) => k.startsWith('Arrow'))
  for (const key of keys) {
    const way = arrows && !key.startsWith('Arrow') ? undefined : WAYS[key]
    const made = button(key, labels[key])
    if (way) made.style.gridArea = way[0]
    ;(way ? ways : others).append(made)
  }
  const [up, down] = ['up', 'down'].map((area) => [...ways.children].some((b) => (b as HTMLElement).style.gridArea.startsWith(area)))
  ways.className = `touch-ways${up || down ? '' : ' touch-flat'}`
  all.className = 'touch-keys'
  all.append(ways, others)
  document.head.append(style)
  document.body.append(all)
  fit()
  addEventListener('resize', fit)
}

/** The keys of the game, and what to call some of them. On a screen that nobody touches there is nothing to see. */
export function touchKeys(...given: (string | string[] | Record<string, string>)[]) {
  const names = given.flat().filter((g): g is string => typeof g === 'string')
  const labels = Object.fromEntries(given.filter((g) => typeof g === 'object' && !Array.isArray(g)).flatMap((g) => Object.entries(g as Record<string, string>)).map(([k, v]) => [keyOf(k), v]))
  const keys = [...new Set([...names, ...Object.keys(labels)].map(keyOf))]
  const begin = () => show(keys, labels)
  const ready = () => {
    if (matchMedia('(pointer: coarse)').matches) begin()
    else addEventListener('touchstart', begin, { once: true, passive: true })
  }
  if (document.body) ready()
  else addEventListener('DOMContentLoaded', ready, { once: true })
}
