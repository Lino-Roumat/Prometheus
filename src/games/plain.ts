// Who is who in a game that draws everything by itself, without the kit and without sprites. Models write such games in
// two ways: a figure is a sign such as 👺, or it is one shape at the place of something with a name.

import type { Use } from './pictures'

const SIGN = /(["'`])(\p{Extended_Pictographic}\ufe0f?)\1/gu
const INSTEAD = /\bsprite\.instead\(\s*\{([^{}]*)\}\s*\)/
const PAIR = /(["'`])((?:(?!\1).)+)\1\s*:\s*(["'`])((?:(?!\3).)+)\3/g

/** Signs that already have a sprite in their place. */
function replaced(code: string): Map<string, string> {
  const there = INSTEAD.exec(code)
  return new Map([...(there?.[1] ?? '').matchAll(PAIR)].map((m) => [m[2]!, m[4]!]))
}

/** The signs a game draws on its canvas. */
export function signsIn(code: string): Use[] {
  if (!/\.fillText\s*\(/.test(code)) return []
  const now = replaced(code)
  const all = new Set([...code.replace(INSTEAD, '').matchAll(SIGN)].map((m) => m[2]!))
  return [...all].map((sign) => ({ name: sign, look: now.get(sign) ?? sign, at: 'sign' }))
}

export function withSign(code: string, { name }: Use, look: string): string {
  const all = replaced(code).set(name, look)
  const says = `sprite.instead({ ${[...all].map(([sign, look]) => `'${sign}': '${look}'`).join(', ')} })`
  return code.replace(INSTEAD, () => says)
}
export const hasInstead = (code: string) => INSTEAD.test(code)

interface Shape { name: string; from: number; to: number; pen: string; args: string[]; round: boolean }

/** The parts of a call, from the place after its bracket. Null when it never ends. */
function argsAt(code: string, from: number): { args: string[]; to: number } | null {
  const args: string[] = []
  let deep = 0
  let begin = from
  for (let i = from; i < code.length && i < from + 400; i++) {
    const c = code[i]!
    if ('([{'.includes(c)) deep++
    if (c === ',' && !deep) {
      args.push(code.slice(begin, i).trim())
      begin = i + 1
    }
    if (')]}'.includes(c) && deep-- === 0) return { args: [...args, code.slice(begin, i).trim()], to: i + 1 }
  }
  return null
}

/** What a person would call it: `e` of `for (const e of enemies)` is "enemies", and `this` is its class. */
function calledAt(code: string, name: string, at: number): string {
  const before = code.slice(0, at)
  if (name === 'this') return ([...before.matchAll(/\bclass\s+([\w$]+)/g)].at(-1)?.[1] ?? 'this').toLowerCase()
  const near = before.slice(-900)
  const of = [...near.matchAll(new RegExp(`\\b(?:const|let|var)\\s+${name}\\s+of\\s+([\\w$.]+)|([\\w$.]+)\\.(?:forEach|map)\\(\\s*\\(?\\s*${name}\\b`, 'g'))].at(-1)
  return (of?.[1] ?? of?.[2])?.split('.').at(-1) ?? name
}

function shapes(code: string): Shape[] {
  const out: Shape[] = []
  for (const m of code.matchAll(/([\w$.]+)\.(fillRect|arc)\s*\(/g)) {
    const call = argsAt(code, m.index + m[0].length)
    const round = m[2] === 'arc'
    if (!call || call.args.length < (round ? 5 : 4)) continue
    const [x, y, wide, high] = call.args as [string, string, string, string]
    const name = /(?<![\w$.])([A-Za-z_$][\w$]*)\.(?:x|px|col|column|cx)\b/.exec(x)?.[1]
    if (!name || !new RegExp(`(?<![\\w$.])${name.replace('$', '\\$')}\\.(?:y|py|row|cy)\\b`).test(y)) continue
    // eyes, and how much life somebody has left
    if (Number(wide) < (round ? 5 : 10) || (!round && Number(high) < 10) || /\b(?:hp|health|life)\b/i.test(wide)) continue
    out.push({ name: calledAt(code, name, m.index), from: m.index, to: call.to, pen: m[1]!, args: call.args, round })
  }
  return out
}
/** Only what is one single shape. Whoever is made of several would keep the others on top of the sprite. */
const single = (code: string) => shapes(code).filter((s, _, all) => all.filter((o) => o.name === s.name).length === 1)

export const shapesIn = (code: string): Use[] =>
  single(code).map(({ name, from }) => ({ name, look: [...code.slice(0, from).matchAll(/fillStyle\s*=\s*["'`]([^"'`$]+)["'`]/g)].at(-1)?.[1] ?? '#868e96', at: 'shape' }))

/** A round one is drawn around its middle. */
export function withShape(code: string, { name }: Use, asked: string): string | null {
  const s = single(code).find((s) => s.name === name)
  if (!s) return null
  const [x, y, wide, high] = s.args as [string, string, string, string]
  const place = s.round ? `(${x}) - (${wide}), (${y}) - (${wide}), (${wide}) * 2, (${wide}) * 2` : `${x}, ${y}, ${wide}, ${high}`
  return `${code.slice(0, s.from)}${s.pen}.drawImage(${asked}, ${place})${code.slice(s.to)}`
}
