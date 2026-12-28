// Numbers the person set with the sliders of a game (libraries/kit/tune.ts), on their way into its code.

import type { Swap } from '../panel/edits'

/** By name: what the code says, and what it should say. */
export type Numbers = Record<string, [was: number, now: number]>

/** Null when it doesn't have the right shape. A page could say anything. */
export function asNumbers(v: unknown): Numbers | null {
  if (!v || typeof v !== 'object' || Array.isArray(v)) return null
  const all = Object.entries(v)
  const ok = all.length <= 40 && all.every(([name, two]) => /^[A-Za-z_$][\w$]{0,40}$/.test(name) && Array.isArray(two) && two.length === 2 && two.every((n) => typeof n === 'number' && Number.isFinite(n)))
  return ok ? (v as Numbers) : null
}

/** From the bracket at this place to the one that closes it. */
function inside(code: string, from: number): [number, number] | null {
  let deep = 0
  for (let i = from; i < code.length; i++) {
    if (code[i] === '{') deep++
    if (code[i] === '}' && --deep === 0) return [from + 1, i]
  }
  return null
}

/** The code with other numbers in it. Null when there is no clear place for them. */
export function withNumbers(code: string, numbers: Numbers): string | null {
  const block = /\bnumbers\s*:\s*\{|\btune\s*\(\s*\{/.exec(code)
  const place = block && inside(code, block.index + block[0].length - 1)
  const missing: string[] = []
  let words = place ? code.slice(...place) : ''
  for (const [name, [was, now]] of Object.entries(numbers)) {
    const key = `(?:^|[\\s,{])["']?${name.replace(/\$/g, '\\$')}["']?\\s*:`
    const there = new RegExp(`(${key}\\s*\\[?\\s*)(-?[\\d._]+(?:e-?\\d+)?)(?![\\w.])`).exec(words)
    // it is there, but as something else than a number
    if (!there && new RegExp(key).test(words)) return null
    if (!there) missing.push(`${name}: ${now}`)
    else if (Number(there[2]!.replaceAll('_', '')) !== was) return null
    else words = words.slice(0, there.index) + there[1] + now + words.slice(there.index + there[0].length)
  }
  // the game has a number of its own accord that its code never said
  if (missing.length && place) words = ` ${missing.join(', ')},${words}`
  if (place) return code.slice(0, place[0]) + words + code.slice(place[1])
  const start = /\bmakeGame\s*\(\s*\{/.exec(code)
  if (!start) return null
  const at = start.index + start[0].length
  return `${code.slice(0, at)} numbers: { ${missing.join(', ')} },${code.slice(at)}`
}

/** The lines that became different, as a change to them. As many lines come along as it takes to find the place. */
export function swapOf(before: string, after: string): Swap | null {
  const [old, now] = [before.split('\n'), after.split('\n')]
  if (old.length !== now.length) return null
  let from = old.findIndex((l, n) => l !== now[n])
  if (from < 0) return null
  const to = old.findLastIndex((l, n) => l !== now[n]) + 1
  const same = (at: number) => old.slice(from, to).every((l, k) => old[at + k]?.trim() === l.trim())
  while (from > 0 && old.filter((_, at) => same(at)).length > 1) from--
  return { find: old.slice(from, to).join('\n'), put: now.slice(from, to).join('\n') }
}

export const written = ({ find, put }: Swap) => `<<<<<<< SEARCH\n${find}\n=======\n${put}\n>>>>>>> REPLACE`
