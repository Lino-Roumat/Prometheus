// What is around the picture of a game: the line with the score, the title, and buttons for a touch screen. All of it is
// written on the page and not into the picture, so it is sharp, and whoever tries the game out can read it.

import type { Keys } from './keys'
import type { Words } from './words'

const STYLE = `
.kit-game,.kit-game body{height:100%;margin:0}
.kit-game body{display:flex;flex-direction:column;background:#16161d;overflow:hidden}
.kit-game body,.kit-tune{color:#f4f1ea;font:16px/1.4 ui-monospace,"Cascadia Mono",Consolas,monospace}
.kit-bar{display:flex;gap:18px;align-items:center;padding:8px 12px;min-height:26px;flex-wrap:wrap}
.kit-bar b{font-weight:700}.kit-bar .kit-space{flex:1}
.kit-stage{position:relative;flex:1;min-height:0;touch-action:none}
.kit-stage canvas{display:block;image-rendering:pixelated}
.kit-veil{position:absolute;inset:0;display:grid;place-content:center;justify-items:center;gap:10px;text-align:center;padding:12px;background:rgba(16,16,22,.78)}
.kit-veil h1{font-size:clamp(24px,7vmin,54px);line-height:1.1;margin:0}.kit-veil p{margin:0;max-width:38em}
.kit-veil small{opacity:.75;font-size:14px}
.kit-say{position:absolute;left:50%;bottom:10px;transform:translateX(-50%);max-width:92%;padding:6px 12px;background:#16161d;color:#fff;text-align:center;pointer-events:none}
:is(.kit-game,.kit-tune) button{font:inherit;color:inherit;background:#33333f;border:0;padding:6px 14px;cursor:pointer}
:is(.kit-game,.kit-tune) button:hover{background:#454554}:is(.kit-game,.kit-tune) :is(button,input):focus-visible{outline:3px solid #ffd43b;outline-offset:2px}
.kit-game .kit-veil .kit-main{background:#ffd43b;color:#16161d;font-weight:700;padding:10px 26px}.kit-game .kit-veil .kit-main:hover{background:#ffe066}
.kit-pad{display:none;justify-content:space-between;padding:8px 12px;user-select:none;touch-action:none}
.kit-pad div{display:flex;gap:8px}.kit-pad button{min-width:56px;min-height:52px;font-size:20px;touch-action:none}
@media (pointer:coarse){.kit-pad{display:flex}.kit-veil small{display:none}}
.kit-tune{border-top:1px solid #33333f;padding:8px 12px;max-height:45%;overflow:auto}
.kit-tune>div{display:grid;grid-template-columns:repeat(auto-fill,minmax(230px,1fr));gap:8px 24px;padding:10px 0 4px}
.kit-tune label{display:grid;grid-template-columns:1fr auto;gap:0 8px;font-size:14px}.kit-tune input{grid-column:1/-1;width:100%;accent-color:#ffd43b;margin:4px 0}
:is(.kit-game,.kit-tune) [hidden]{display:none!important}
.kit:not(.kit-game) .kit-tune{position:fixed;inset:auto 0 0;z-index:9;background:#16161de6}`

/** Part of the page, with its words and what is in it. */
export function part(kind: string, className = '', ...inside: (Node | string)[]): HTMLElement {
  const made = document.createElement(kind)
  if (className) made.className = className
  made.append(...inside)
  return made
}
export function button(words: string, onClick: () => void, className = ''): HTMLButtonElement {
  const made = part('button', className, words) as HTMLButtonElement
  made.type = 'button'
  made.onclick = onClick
  return made
}

/** Puts something on the page, one under the other. A script at the top of a page runs before there is a body. */
export function show(...what: HTMLElement[]) {
  style()
  if (document.body) document.body.append(...what)
  else document.addEventListener('DOMContentLoaded', () => document.body.append(...what), { once: true })
}

function style() {
  if (document.querySelector('style[data-kit]')) return
  document.documentElement.classList.add('kit')
  const made = part('style', '', STYLE)
  made.dataset.kit = ''
  document.head.append(made)
}

export class Screen {
  readonly stage = part('div', 'kit-stage')
  private bar = part('div', 'kit-bar')
  private veil = part('div', 'kit-veil')
  private said = part('div', 'kit-say')
  private quiet = 0
  /** When the words over the game came. */
  private since = 0

  constructor(private words: Words, keys: Keys, pad: 'jump' | 'above' | 'puzzle') {
    document.documentElement.classList.add('kit-game')
    this.said.hidden = true
    this.said.role = 'status'
    this.stage.append(this.veil, this.said)
    show(this.bar, this.stage, this.touch(keys, pad))
  }

  /** Buttons that count as keys while they are held. */
  private touch(keys: Keys, kind: string): HTMLElement {
    const key = (sign: string, name: string, label: string) => {
      const b = button(sign, () => {})
      b.setAttribute('aria-label', label)
      b.onpointerdown = (e) => { e.preventDefault(); b.setPointerCapture(e.pointerId); keys.press(name) }
      b.onpointerup = b.onpointercancel = () => keys.release(name)
      return b
    }
    const [left, right] = [key('◀', 'arrowleft', 'left'), key('▶', 'arrowright', 'right')]
    if (kind === 'jump') return part('div', 'kit-pad', part('div', '', left, right), part('div', '', key(this.words.jump, ' ', this.words.jump)))
    return part('div', 'kit-pad', part('div', '', left, right), part('div', '', key('▲', 'arrowup', 'up'), key('▼', 'arrowdown', 'down')))
  }

  /** The line above the game: names with what they stand at, and buttons. One that is only a sign has a name too. */
  show(counts: [string, string | number][], buttons: [sign: string, act: () => void, name?: string][] = []) {
    const words = JSON.stringify([counts, buttons.map((b) => b[0])])
    if (this.bar.dataset.words === words) return
    this.bar.dataset.words = words
    this.bar.replaceChildren(
      ...counts.map(([name, n]) => part('span', '', `${name} `, part('b', '', String(n)))), part('span', 'kit-space'),
      ...buttons.map(([sign, act, name]) => {
        const made = button(sign, () => { act(); (document.activeElement as HTMLElement | null)?.blur() })
        if (name) Object.assign(made, { title: name, ariaLabel: name })
        return made
      }),
    )
  }

  /** Words over the whole game, with a button that goes on. */
  cover(title: string, lines: string[], how: string, go: string, onGo: () => void) {
    const main = button(go, onGo, 'kit-main')
    this.veil.replaceChildren(part('h1', '', title), ...lines.filter(Boolean).map((l) => part('p', '', l)), main, ...(how ? [part('small', '', how)] : []))
    this.veil.hidden = false
    this.since = performance.now()
  }
  uncover() {
    this.veil.hidden = true
  }
  /** They have been there for a moment. */
  get calm() {
    return performance.now() - this.since > 500
  }

  /** A short word to the player, which goes away by itself. */
  say(words: string, seconds = 2.5) {
    clearTimeout(this.quiet)
    this.said.textContent = words
    this.said.hidden = false
    this.quiet = window.setTimeout(() => (this.said.hidden = true), seconds * 1000)
  }
}
