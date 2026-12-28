// Which keys a game listens to, read from its code, and buttons on the screen for them (libraries/touch). So a game that
// was made for a keyboard can be played on a phone, and no model has to change it.

import { keyOf, NUMBERS, written } from '../../libraries/touch/names'
import { touchesKeys } from '../panel/libraries'

const KEY = /^(?:Arrow(?:Left|Right|Up|Down)|Space(?:bar)?|Enter|Escape|Shift|Key[A-Z]|Digit\d|[a-z\d ])$/i
const HOLDS = String.raw`\w*(?:keys?|held|pressed|input|controls)\w*`
const WAYS = { w: keyOf('up'), a: keyOf('left'), s: keyOf('down'), d: keyOf('right') }
const ORDER = ['left', 'right', 'up', 'down', 'a', 'd', 'w', 's', 'space', 'enter'].map(keyOf)
/** More have no room, and a game with so many is none for a phone. */
const MOST = 12

const BY_NUMBER = Object.fromEntries(Object.entries(NUMBERS).map(([key, n]) => [n, key]))

export function keysIn(code: string): string[] {
  const found = new Set<string>()
  const add = (key?: string) => { if (key && KEY.test(key)) found.add(keyOf(key)) }
  const each = (what: RegExp, at = 1) => { for (const m of code.matchAll(what)) add(m[at]) }
  each(/\b(?:key|code)\b(?:\.toLowerCase\(\))?\s*={2,3}\s*(["'`])(.*?)\1/g, 2)
  each(/\bcase\s+(["'`])(.*?)\1\s*:/g, 2)
  each(new RegExp(String.raw`\b${HOLDS}\[\s*(["'\`])(.*?)\1\s*\]`, 'gi'), 2)
  each(new RegExp(String.raw`\b${HOLDS}\.(Space|Enter|Shift|Key[A-Z]|[wasd])\b`, 'g'))
  each(/\b(Arrow(?:Left|Right|Up|Down))\b/g)
  for (const [, list] of code.matchAll(/\[([^[\]\n]*)\]\s*\.includes\(\s*\w+\.(?:key|code)\b/g)) for (const m of list!.matchAll(/(["'`])(.*?)\1/g)) add(m[2])
  for (const [, number] of code.matchAll(/\b(?:keyCode|which)\s*={2,3}\s*(\d+)/g)) add(BY_NUMBER[Number(number)] ?? String.fromCharCode(Number(number)).toLowerCase())
  // Phaser has names of its own for them
  const cursors = /(\w+)\s*=\s*[\w.]*\.createCursorKeys\(/.exec(code)?.[1]
  if (cursors) for (const [, way] of code.matchAll(new RegExp(String.raw`\b${cursors}\.(left|right|up|down|space|shift)\b`, 'g'))) found.add(keyOf(way!))
  for (const [, inside] of code.matchAll(/\.addKeys?\(([^)]*)\)/g)) for (const [key] of inside!.replace(/[\w.]*KeyCodes\./g, '').matchAll(/\b(?:[A-Za-z]|SPACE|ENTER|ESC|SHIFT|LEFT|RIGHT|UP|DOWN)\b/g)) found.add(keyOf(key.toLowerCase()))
  // some games ask for "p" and "P"
  for (const key of found) if (key !== key.toLowerCase() && found.has(key.toLowerCase())) found.delete(key)
  // both kinds of keys for the ways: one is enough
  const letters = Object.entries(WAYS)
  if (letters.filter(([l, arrow]) => found.has(arrow) && (found.has(l) || found.has(l.toUpperCase()))).length > 1) for (const [l] of letters) found.delete(l), found.delete(l.toUpperCase())
  const place = (key: string) => (ORDER.indexOf(key) + 1 || ORDER.length + 1)
  return [...found].sort((a, b) => place(a) - place(b)).slice(0, MOST)
}

/** It can be played with a finger. A game of the kit has buttons for that. */
export const forFingers = (page: string) => /\bmakeGame\s*\(|\btouch(?:start|end|move)\b|\bpointer(?:down|up|move)\b|\.input\.on\(/.test(page) || touchesKeys(page) || !/\bkey(?:down|up|press)\b|\bcreateCursorKeys\b|\.addKeys?\(/i.test(page)

/** The code with buttons for these keys. Null when we don't know any. */
export function withTouch(code: string, keys: string[]): string | null {
  if (!keys.length) return null
  const words = `<script src="touch-keys.js"></script>\n<script>touchKeys(${keys.map((k) => `'${written(k)}'`).join(', ')})</script>\n`
  const end = code.search(/<\/body\s*>(?![^]*<\/body)/i)
  return end < 0 ? `${code.trimEnd()}\n${words}` : code.slice(0, end) + words + code.slice(end)
}
