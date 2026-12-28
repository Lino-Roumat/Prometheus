// The numbers of a game: how fast, how high, how many. Each becomes a slider, and the game reads them anew all the time,
// so a change is felt at once.

/** A number, or one with the least and the most the slider goes to. */
export type Given = number | [now: number, least: number, most: number]

export interface Slider {
  name: string
  label: string
  /** What the code of the game says. */
  was: number
  least: number
  most: number
  step: number
}

/** What everybody uses, with ends that still make a game. */
const KNOWN: Record<string, { label: string; ends: [number, number] }> = {
  speed: { label: 'Speed', ends: [40, 600] },
  jump: { label: 'Jump height', ends: [150, 1000] },
  gravity: { label: 'Gravity', ends: [200, 3000] },
  enemySpeed: { label: 'Speed of the enemies', ends: [0, 400] },
  sight: { label: 'How far enemies see', ends: [0, 12] },
  lives: { label: 'Lives', ends: [1, 9] },
  stepTime: { label: 'Time for a step', ends: [40, 500] },
}

/** "windPower" as "Wind power". */
function labelOf(name: string): string {
  const words = name.replace(/([a-z\d])([A-Z])/g, '$1 $2').replace(/[_-]+/g, ' ').toLowerCase().trim()
  return words.charAt(0).toUpperCase() + words.slice(1)
}

/** About a hundred places on the slider, each a number people would write. */
function stepOf(least: number, most: number, was: number): number {
  const rough = (most - least) / 100
  if (Number.isInteger(was) && Number.isInteger(least) && rough <= 1) return 1
  const ten = 10 ** Math.floor(Math.log10(rough))
  return [1, 2, 5, 10].map((n) => n * ten).find((n) => n >= rough * 0.999)!
}

export function slidersOf(given: Record<string, Given>): Slider[] {
  return Object.entries(given).flatMap(([name, g]) => {
    const [was, ...own] = Array.isArray(g) ? g : [g]
    if (typeof was !== 'number' || !Number.isFinite(was)) return []
    const ends = own.length === 2 ? own : (KNOWN[name]?.ends ?? (was === 0 ? [0, 10] : was > 0 ? [0, was * 3] : [was * 3, 0]))
    const [least, most] = [Math.min(ends[0]!, was), Math.max(ends[1]!, was)]
    return [{ name, label: KNOWN[name]?.label ?? labelOf(name), was, least, most, step: stepOf(least, most, was) }]
  })
}

const PLACE = 'game-kit numbers'
type Kept = Record<string, { was: number; now: number }>

/** What the person set the last time. A number that was changed in the code since then counts more. */
export function remembered(sliders: Slider[]): Record<string, number> {
  let kept: Kept = {}
  try {
    kept = JSON.parse(localStorage.getItem(PLACE) ?? '{}') as Kept
  } catch {
    // no place to keep things, or something else lies there
  }
  return Object.fromEntries(sliders.map((s) => {
    const k = kept?.[s.name]
    return [s.name, k?.was === s.was && typeof k.now === 'number' ? k.now : s.was]
  }))
}

export function remember(sliders: Slider[], now: Record<string, number>): void {
  const kept: Kept = Object.fromEntries(changed(sliders, now).map((s) => [s.name, { was: s.was, now: now[s.name]! }]))
  try {
    if (Object.keys(kept).length) localStorage.setItem(PLACE, JSON.stringify(kept))
    else localStorage.removeItem(PLACE)
  } catch {
    // then it is only for now
  }
}

export const changed = (sliders: Slider[], now: Record<string, number>) => sliders.filter((s) => now[s.name] !== s.was)
