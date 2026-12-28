// The sliders under a game that is being made. In a game that was given to somebody else they stay away.

import { changed, remember, remembered, slidersOf, type Given, type Slider } from './numbers'
import { button, part, show } from './screen'
import type { Words } from './words'

/** Inside Prometheus the app writes changed numbers into the game. In the window of the Play button nobody hears us. */
const inPreview = () => { const app = (window as { __prometheus?: { alone?: boolean } }).__prometheus; return !!app && !app.alone }
export const beingMade = () => inPreview() || location.hostname === 'play.localhost' || /[?&]tune\b/.test(location.search)

/** Says to Prometheus what is different, by name: what the code says, and what it is now. See `src/panel/creation.ts`. */
function tell(sliders: Slider[], now: Record<string, number>) {
  if (inPreview()) parent.postMessage({ creation: { numbers: Object.fromEntries(changed(sliders, now).map((s) => [s.name, [s.was, now[s.name]]])) } }, '*')
}

/** The numbers of a game, live. With sliders for them while the game is being made. */
export function tune(given: Record<string, Given>, words: Words, onChange: (name: string, now: number) => void = () => {}): Record<string, number> {
  const sliders = slidersOf(given)
  if (!beingMade()) return Object.fromEntries(sliders.map((s) => [s.name, s.was]))
  const now = remembered(sliders)
  if (!sliders.length) return now
  const rows = part('div')
  const copied = part('span')
  rows.hidden = true

  const draw = () => {
    copied.textContent = ''
    const different = changed(sliders, now).length > 0
    before.hidden = !different
    copy.hidden = !different || inPreview()
  }
  const say = () => {
    remember(sliders, now)
    tell(sliders, now)
    draw()
  }
  const inputs = sliders.map((s) => {
    const input = part('input') as HTMLInputElement
    const value = part('b', '', String(now[s.name]))
    Object.assign(input, { type: 'range', min: String(s.least), max: String(s.most), step: String(s.step), value: String(now[s.name]) })
    const set = (n: number) => {
      now[s.name] = n
      value.textContent = String(n)
      onChange(s.name, n)
    }
    input.oninput = () => { set(Number(input.value)); say() }
    // the arrow keys belong to the game again
    input.onpointerup = () => input.blur()
    rows.append(part('label', '', s.label, value, input))
    return { s, input, set }
  })
  const before = button(words.asBefore, () => {
    for (const { s, input, set } of inputs) { input.value = String(s.was); set(s.was) }
    say()
  })
  const copy = button(words.copy, () => {
    const text = `${words.set} ${changed(sliders, now).map((s) => `${s.name}: ${now[s.name]}`).join(', ')}`
    void navigator.clipboard.writeText(text).then(() => (copied.textContent = words.copied), () => (copied.textContent = text))
  })
  const open = button(words.tune, () => {
    rows.hidden = !rows.hidden
    open.textContent = rows.hidden ? words.tune : words.tuned
    open.setAttribute('aria-expanded', String(!rows.hidden))
    open.blur()
  })
  open.setAttribute('aria-expanded', 'false')
  show(part('div', 'kit-tune', open, ' ', before, ' ', copy, ' ', copied, rows))
  draw()
  tell(sliders, now)
  return now
}
