// Which keys a game listens to, read from its code, and buttons on the screen for them (libraries/touch). So a game that
// was made for a keyboard can be played on a phone, and no model has to change it.

import { touchesKeys } from '../panel/libraries'

const KEY = /^(?:Arrow(?:Left|Right|Up|Down)|Space(?:bar)?|Enter|Escape|Shift|Key[A-Z]|Digit\d|[a-z\d ])$/i
const HOLDS = String.raw`\w*(?:keys?|held|pressed|input|controls)\w*`
const NUMBERS: Record<string, string> = { 37: 'ArrowLeft', 38: 'ArrowUp', 39: 'ArrowRight', 40: 'ArrowDown', 32: ' ', 13: 'Enter', 27: 'Escape', 16: 'Shift' }
const WAYS = { w: 'ArrowUp', a: 'ArrowLeft', s: 'ArrowDown', d: 'ArrowRight' }
const ORDER = ['ArrowLeft', 'ArrowRight', 'ArrowUp', 'ArrowDown', 'a', 'd', 'w', 's', ' ', 'Enter']
/** More have no room, and a game with so many is none for a phone. */
const MOST = 12

/** As a browser calls it, also where the game compares small letters. */
const CALLED = Object.fromEntries(Object.values(NUMBERS).map((key) => [key.toLowerCase(), key]))
const named = (key: string) => CALLED[key.toLowerCase().replace(/^space(?:bar)?$/, ' ')] ?? key.replace(/^(?:Key([A-Z])|Digit(\d))$/, (_, letter, digit) => letter?.toLowerCase() ?? digit)

export function keysIn(code: string): string[] {
  const found = new Set<string>()
  const add = (key?: string) => { if (key && KEY.test(key)) found.add(named(key)) }
  const each = (what: RegExp, at = 1) => { for (const m of code.matchAll(what)) add(m[at]) }
  each(/\b(?:key|code)\b(?:\.toLowerCase\(\))?\s*={2,3}\s*(["'`])(.*?)\1/g, 2)
  each(/\bcase\s+(["'`])(.*?)\1\s*:/g, 2)
  each(new RegExp(String.raw`\b${HOLDS}\[\s*(["'\`])(.*?)\1\s*\]`, 'gi'), 2)
  each(new RegExp(String.raw`\b${HOLDS}\.(Space|Enter|Shift|Key[A-Z]|[wasd])\b`, 'g'))
  each(/\b(Arrow(?:Left|Right|Up|Down))\b/g)
  for (const [, list] of code.matchAll(/\[([^[\]\n]*)\]\s*\.includes\(\s*\w+\.(?:key|code)\b/g)) for (const m of list!.matchAll(/(["'`])(.*?)\1/g)) add(m[2])
  for (const [, number] of code.matchAll(/\b(?:keyCode|which)\s*={2,3}\s*(\d+)/g)) add(NUMBERS[number!] ?? String.fromCharCode(Number(number)).toLowerCase())
  // Phaser has names of its own for them
  const cursors = /(\w+)\s*=\s*[\w.]*\.createCursorKeys\(/.exec(code)?.[1]
  if (cursors) for (const [, way] of code.matchAll(new RegExp(String.raw`\b${cursors}\.(left|right|up|down|space|shift)\b`, 'g'))) add(way === 'space' ? ' ' : way === 'shift' ? 'Shift' : `Arrow${way![0]!.toUpperCase()}${way!.slice(1)}`)
  for (const [, inside] of code.matchAll(/\.addKeys?\(([^)]*)\)/g)) for (const [key] of inside!.replace(/[\w.]*KeyCodes\./g, '').matchAll(/\b(?:[A-Za-z]|SPACE|ENTER|ESC|SHIFT|LEFT|RIGHT|UP|DOWN)\b/g)) add({ LEFT: 'ArrowLeft', RIGHT: 'ArrowRight', UP: 'ArrowUp', DOWN: 'ArrowDown', SPACE: ' ', ENTER: 'Enter', ESC: 'Escape', SHIFT: 'Shift' }[key] ?? key.toLowerCase())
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
  const words = `<script src="touch-keys.js"></script>\n<script>touchKeys(${keys.map((k) => `'${k === ' ' ? 'Space' : k}'`).join(', ')})</script>\n`
  const end = code.search(/<\/body\s*>(?![^]*<\/body)/i)
  return end < 0 ? `${code.trimEnd()}\n${words}` : code.slice(0, end) + words + code.slice(end)
}
