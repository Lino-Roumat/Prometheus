import type { Tune } from '../../libraries/sounds/notes'
import type { Sound } from '../../libraries/sounds/set'
import { placeFor } from './pictures'

export interface Heard {
  /** The name of the piece or of what happens, or of what goes up or down, such as "hero.hp". */
  name: string
  /** What is heard now, such as "laser low". Empty when it is silent. */
  sound: string
  at: 'up' | 'down' | 'jump' | 'played' | 'music'
}

const PLAYED = /(?<![.\w$])(sound|readySound)\(\s*(["'`])([\w -]+)\2\s*\)/g
const TUNE = /(?<![.\w$])(music|readyMusic)\(\s*(["'`])([\w -]*)\2\s*\)/

/** The game has something of its own with this name. */
const owns = (code: string, name: string) => new RegExp(`\\b(?:function|const|let|var|class)\\s+${name}\\b`).test(code)
const callOf = (code: string, name: 'sound' | 'music') => (owns(code, name) ? { sound: 'readySound', music: 'readyMusic' }[name] : name)

// ---- lines where something happens ----

const VALUE = String.raw`(?:(?!\/\/)[^;\n(){}]|\((?:[^()\n]|\([^()\n]*\))*\))+`
const PATH = String.raw`((?:[\w$]+\.)*`
const UP = new RegExp(`${PATH}\\w*(?:gold|coins?|score|points?|money|loot|gems?|level|stage|floor|depth|wave|hp|health|lives|hearts?|xp|exp))(?:\\+\\+|\\s*\\+=\\s*${VALUE})`, 'i')
const DOWN = new RegExp(`${PATH}\\w*(?:hp|health|lives|life|hearts?))(?:--|\\s*-=\\s*${VALUE})`, 'i')
const JUMP = new RegExp(`${PATH}(?:vy|dy|velocityY|speedY|ySpeed|vely))\\s*=\\s*-${VALUE}`, 'i')
const BEFORE = /(?:sound|readySound)\(\s*(["'`])([\w -]+)\1\s*\);\s*$/

interface Moment { at: 'up' | 'down' | 'jump'; name: string; sound: string; from: number; to: number; begin: number; bare: boolean }

/** Only statements that stand for themselves, so something can stand in front of them. */
function moments(code: string): Moment[] {
  const out: Moment[] = []
  let begin = 0
  for (const line of code.split('\n')) {
    for (const [at, what] of [['up', UP], ['down', DOWN], ['jump', JUMP]] as const) {
      const m = line.length < 300 ? what.exec(line) : null
      if (!m) continue
      const [head, tail] = [line.slice(0, m.index), line.slice(m.index + m[0].length).trim()]
      const there = BEFORE.exec(head)
      const last = head.slice(0, there?.index ?? head.length).trim().at(-1) ?? ''
      if (!'{;)'.includes(last) || !(tail === '' || /^(?:[;}]|\/\/)/.test(tail))) continue
      const name = at === 'jump' ? m[1]!.split('.').at(-2) ?? '' : m[1]!.replace(/^this\./, '')
      out.push({ at, name, sound: there?.[2] ?? '', from: begin + m.index, to: begin + m.index + m[0].trimEnd().length, begin: begin + (there?.index ?? m.index), bare: last === ')' && !there })
    }
    begin += line.length + 1
  }
  return out
}

/** Everything that can be heard, each only once, and the music. */
export function heardIn(code: string): Heard[] {
  const out = new Map<string, Heard>()
  for (const { at, name, sound } of moments(code)) if (!out.get(`${at} ${name}`)?.sound) out.set(`${at} ${name}`, { at, name, sound })
  const heard = new Set([...out.values()].map((h) => h.sound))
  for (const [, , , name] of code.matchAll(PLAYED)) if (!heard.has(name!)) out.set(`${name}()`, { name: name!, sound: name!, at: 'played' })
  const tune = TUNE.exec(code)
  return [...out.values(), { name: 'music', sound: tune?.[3] ?? '', at: 'music' }]
}

// ---- sounds somebody made for this game ----

const MADE = /[ \t]*\bsound\.make\(\s*(["'`])([\w -]+)\1\s*,\s*(\[[^\]]*\]|\{[^{}]*\})\s*,?\s*\);?/g
const isNumbers = (v: unknown): v is number[] => Array.isArray(v) && v.length < 22 && v.every((n) => n === undefined || Number.isFinite(n))

function soundFrom(words: string): Sound | null {
  if (words.startsWith('[')) {
    const all = words.slice(1, -1).split(',').map((n) => (n.trim() === '' ? undefined : Number(n)))
    return isNumbers(all) ? all : null
  }
  const [parts, numbers] = [[...words.matchAll(/\b(lead|second|bass|drums)\s*:\s*(["'`])([^"'`]*)\2/g)], [...words.matchAll(/\b(speed|higher|louder)\s*:\s*(-?[\d.]+)/g)]]
  const tune = Object.fromEntries([...parts.map((m) => [m[1]!, m[3]!]), ...numbers.map((m) => [m[1]!, Number(m[2])])]) as unknown as Tune
  if (/\bsoft\s*:\s*true/.test(words)) tune.soft = true
  return tune.speed > 0 ? tune : null
}
export function madeSounds(code: string): Map<string, Sound> {
  const out = new Map<string, Sound>()
  for (const [, , name, words] of code.matchAll(MADE)) {
    const sound = soundFrom(words!)
    if (sound) out.set(name!.toLowerCase(), sound)
  }
  return out
}

const short = (n: number) => String(Number(n.toPrecision(3)))
function wordsOf(sound: Sound): string {
  if (Array.isArray(sound)) return `[${sound.map((n) => (n === undefined ? '' : short(n))).join(', ')}]`
  return `{ ${Object.entries(sound).map(([k, v]) => `${k}: ${typeof v === 'string' ? `'${v}'` : typeof v === 'number' ? short(v) : v}`).join(', ')} }`
}

// ---- putting it in ----

const within = (code: string, from: number, to: number, now: string) => code.slice(0, from) + now + code.slice(to)

/** The code with this sound for this use of it. An empty one is silence. Null when there is no place for it. */
export function withSound(code: string, name: string, use: Heard, made?: Sound): string | null {
  const there = [...code.matchAll(MADE)].filter((m) => m[2]!.toLowerCase() === name)
  const call = callOf(code, use.at === 'music' ? 'music' : 'sound')
  if (made) {
    const words = `sound.make('${name}', ${wordsOf(made)})`.replace(/^sound/, callOf(code, 'sound'))
    const last = there.at(-1)
    if (last) code = within(code, last.index, last.index + last[0].length, words)
    else {
      const at = placeFor(code, 'ready-sounds')
      if (!at) return null
      code = `${at[0]}\n${words}\n${at[1].replace(/^\n/, '')}`
    }
  }
  if (use.at === 'music') {
    if (TUNE.test(code)) return code.replace(TUNE, (_, call: string) => `${call}('${name}')`)
    if (!name) return code
    const at = placeFor(code, 'ready-sounds')
    return at && `${at[0]}\n${call}('${name}')\n${at[1].replace(/^\n/, '')}`
  }
  if (use.at === 'played') return name ? code.replace(PLAYED, (all, call: string, _, now: string) => (now === use.sound ? `${call}('${name}')` : all)) : code.replace(new RegExp(PLAYED.source + ';?[ \\t]*', 'g'), (all, _, __, now: string) => (now === use.sound ? '' : all))
  for (const m of moments(code).filter((m) => m.at === use.at && m.name === use.name).reverse()) {
    const does = code.slice(m.from, m.to)
    const says = name ? `${call}('${name}'); ${does}` : does
    // without a bracket only the first of two would belong to the "if" in front of them
    if (m.bare && name) code = within(code, m.begin, m.to + (code[m.to] === ';' ? 1 : 0), `{ ${says} }`)
    else code = within(code, m.begin, m.to, says)
  }
  return name ? (placeFor(code, 'ready-sounds')?.join('') ?? null) : code
}
