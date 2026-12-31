import { meant } from '../../libraries/sprites'
import { colourOf } from '../../libraries/sprites/colours'
import { mirrored, type Sprite } from '../../libraries/sprites/set'
import { drawsSprites } from '../panel/libraries'
import { type Drawing, readyOf } from './pixels'
import { hasInstead, shapesIn, signsIn, withShape, withSign } from './plain'

/** Somebody or something in a game that has a look. */
export interface Use {
  name: string
  /** Such as "slime purple", a sign or a colour. */
  look: string
  at: 'drawn' | 'sign' | 'shape'
}

const ours = (names: string) => new RegExp(`<script\\b[^>]*\\bsrc\\s*=\\s*["']?(?:\\./)?(?:${names})\\.js["']?[^>]*>\\s*<\\/script\\s*>`, 'i')
const ASKED = /(\bsprite(?:\.(?:url|walk))?\(\s*)(["'`])([\w #-]+)\2(?:(\s*,\s*)(["'`])([\w #-]*)\5)?/g
const MADE = /[ \t]*\bsprite\.make\(\s*(["'`])([\w -]+)\1\s*,\s*`([^`]*)`(?:\s*,\s*(["'`])([\w #]*)\4)?(?:\s*,\s*(\{[^{}]*\}))?\s*,?\s*\);?/g

/** It is worth offering pictures for it. */
export const isGame = (code: string) => /\bgame-(?:map|turns|fight|deck|items|story)\.js|\bPhaser\s*\.|ready-sprites\.js/.test(code) || drawsSprites(code) || (/<canvas\b/i.test(code) && /\bkey(?:down|up)\b/i.test(code))
/** Everything in it with a look, each only once. */
export function usesIn(code: string): Use[] {
  const out = new Map<string, Use>()
  for (const [, , , name, , , colour] of code.matchAll(ASKED)) {
    const look = `${name} ${colour ?? ''}`.trim()
    out.set(`${look}()`, { name: look, look, at: 'drawn' })
  }
  return [...out.values(), ...shapesIn(code), ...signsIn(code)]
}

/** The pictures somebody drew for this game, by name. */
export function madeIn(code: string): Map<string, Sprite> {
  const out = new Map<string, Sprite>()
  for (const [, , name, words, , colour, own] of code.matchAll(MADE)) {
    const rows = words!.trim().split('\n').map((r) => mirrored(r.trim()))
    const wide = rows[0]!.length
    if (rows.length < 4 || rows.length > 48 || wide < 4 || wide > 48 || rows.some((r) => r.length !== wide)) continue
    const letters = Object.fromEntries([...(own ?? '').matchAll(/["']?([A-Za-z0-9])["']?\s*:\s*["'](#[0-9a-fA-F]{3,8})["']/g)].map((m) => [m[1]!, m[2]!]))
    const one = name!.toLowerCase()
    out.set(one, { name: one, colour: colourOf(colour ?? '') ? colour! : 'grey', rows, ...(Object.keys(letters).length > 0 && { own: letters }) })
  }
  return out
}

/** What a look shows: one made for this game, or a ready one. Null for a sign or a plain colour. */
export function drawingOf(look: string, made: Map<string, Sprite>): Drawing | null {
  const all = look.trim().split(/[\s,]+/)
  const mine = all.map((w) => made.get(w.toLowerCase())).findLast(Boolean)
  const sprite = mine ?? meant(look)?.sprite
  if (!sprite) return null
  const colour = all.find((w) => colourOf(w))
  return { name: sprite.name, colour: colour ?? sprite.colour, rows: sprite.rows, own: sprite.own }
}

const quoted = (own: Record<string, string>) => `{ ${Object.entries(own).map(([l, c]) => `'${l}': '${c}'`).join(', ')} }`
const makes = ({ name, colour, rows, own }: Drawing) => `sprite.make('${name}', \`\n${rows.join('\n')}\n\`, '${colour}'${own && Object.keys(own).length ? `, ${quoted(own)}` : ''})`

/** The code with this picture in it, for this use of it when one is given. Null when there is no place for it. */
export function withPicture(code: string, drawing: Drawing, use?: Use): string | null {
  const ready = readyOf(drawing)
  const instead = use?.at === 'sign' && !hasInstead(code)
  const there = [...code.matchAll(MADE)].filter((m) => m[2]!.toLowerCase() === drawing.name)
  // the last one counts, and the others only confuse
  for (const m of there.slice(ready ? 0 : 1).reverse()) code = code.slice(0, m.index) + code.slice(m.index + m[0].length).replace(/^\n/, '')
  if (instead || use?.at === 'shape') {
    const at = placeFor(code)
    if (!at) return null
    code = instead ? `${at[0]}\nsprite.instead({  })\n${at[1].replace(/^\n/, '')}` : at.join('')
  }
  if (!ready) {
    const first = there[0]
    if (first) code = code.slice(0, first.index) + makes(drawing) + code.slice(first.index + first[0].length)
    else {
      const at = placeFor(code)
      if (!at) return null
      code = at[0] + `\n${makes(drawing)}\n` + at[1].replace(/^\n/, '')
    }
  }
  const usual = ready ? ready.colour : drawing.colour
  const look = drawing.colour === usual ? drawing.name : `${drawing.name} ${drawing.colour}`
  return use ? withLook(code, use, look, drawing) : code
}

/** The page with the line that asks for the ready pictures or sounds, unless they are there already. */
export const withOurs = (code: string, name: 'ready-sprites' | 'ready-sounds' = 'ready-sprites') =>
  ours(name).test(code) ? code : code.replace(/<script\b/i, `<script src="${name}.js"></script>\n$&`)

/** Cut where a picture can be made: at the beginning of the first script after ours. Ours is put in when it is missing. */
export function placeFor(code: string, name: 'ready-sprites' | 'ready-sounds' = 'ready-sprites'): [string, string] | null {
  code = withOurs(code, name)
  const there = ours(name).exec(code)
  if (!there) return null
  const after = there.index + there[0].length
  const next = /<script\b(?![^>]*\bsrc\s*=)[^>]*>/i.exec(code.slice(after))
  if (!next) return null
  const at = after + next.index + next[0].length
  return [code.slice(0, at), code.slice(at)]
}

function withLook(code: string, use: Use, look: string, { name, colour }: Drawing): string | null {
  if (use.at === 'sign') return withSign(code, use, look)
  if (use.at === 'shape') return withShape(code, use, `sprite('${name}'${look === name ? '' : `, '${colour}'`})`)
  return code.replace(ASKED, (all, open: string, q: string, was: string, _comma, _q, tone?: string) => {
    if (`${was} ${tone ?? ''}`.trim() !== use.look) return all
    return `${open}${q}${name}${q}${look === name ? '' : `, ${q}${colour}${q}`}`
  })
}
