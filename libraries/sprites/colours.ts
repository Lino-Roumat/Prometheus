// The colours of the sprites. A few letters are always the same, and four are tones of a colour that can be chosen.

/** Letters that mean the same in every sprite. A dot is nothing. */
export const FIXED: Record<string, string> = {
  k: '#1a1c2c', D: '#38465a', d: '#566a80', g: '#94a7bb', h: '#d3dce6', w: '#f4f4f4', y: '#ffcd5d', Y: '#d99a2b', o: '#ff9d3b', c: '#4cc9f0',
  n: '#a9714b', m: '#7a4a33', M: '#4f2e25', s: '#f4c79c', S: '#cf9670', r: '#d8404a', R: '#93253d', p: '#ff9aa8',
}
/** Names of colours that look right beside each other. Any `#rrggbb` works too. */
export const COLOURS: Record<string, string> = {
  red: '#d8404a', orange: '#ee7f3b', yellow: '#f5c542', green: '#46b95c', teal: '#27a19a', blue: '#3f74d9', purple: '#8a4fc7', pink: '#ec7ab5',
  brown: '#96603f', grey: '#8b9bb0', white: '#e3e9f0', black: '#565d82',
}
/** Other words models use for them. */
const SAME: Record<string, string> = { gray: 'grey', silver: 'grey', gold: 'yellow', golden: 'yellow', violet: 'purple', cyan: 'teal', lime: 'green', dark: 'black' }

type Three = [number, number, number]

function toTone([r, g, b]: Three): Three {
  const [high, low] = [Math.max(r, g, b), Math.min(r, g, b)]
  const [light, far] = [(high + low) / 2, high - low]
  if (!far) return [0, light, 0]
  const hue = high === r ? ((g - b) / far + 6) % 6 : high === g ? (b - r) / far + 2 : (r - g) / far + 4
  return [hue / 6, light, far / (1 - Math.abs(2 * light - 1))]
}

function toHex([hue, light, full]: Three): string {
  const far = full * Math.min(light, 1 - light)
  const part = (n: number) => {
    const k = (n + hue * 12) % 12
    return Math.round(255 * (light - far * Math.max(-1, Math.min(k - 3, 9 - k, 1)))).toString(16).padStart(2, '0')
  }
  return `#${part(0)}${part(8)}${part(4)}`
}

/** The same colour in more or less light. Shadows go towards blue and light towards yellow, as in nature. */
function tone(colour: string, by: number): string {
  const [hue, light, full] = toTone([1, 3, 5].map((at) => Number.parseInt(colour.slice(at, at + 2), 16) / 255) as Three)
  const turn = (by < 0 ? 0.03 : -0.03) * (hue > 0.17 && hue < 0.67 ? 1 : -1)
  return toHex([(hue + turn + 1) % 1, Math.max(0, Math.min(1, light + by)), full * (by > 0 ? 0.95 : 1)])
}

/** `#rrggbb` for a name or for any way of writing it so. Null for other words. */
export function colourOf(word: string): string | null {
  const said = word.toLowerCase()
  const name = COLOURS[SAME[said] ?? said]
  if (name) return name
  const short = /^#([0-9a-f])([0-9a-f])([0-9a-f])$/.exec(said)
  if (short) return `#${short.slice(1).map((c) => c + c).join('')}`
  return /^#[0-9a-f]{6}$/.test(said) ? said : null
}

/** What each letter stands for. 1 is the light tone of the chosen colour, 2 is the colour, 3 and 4 are its shadows. */
export const letters = (colour: string): Record<string, string> => ({ ...FIXED, 1: tone(colour, 0.16), 2: colour, 3: tone(colour, -0.16), 4: tone(colour, -0.28) })
