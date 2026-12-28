// The checks of the game kit that say when a level can't be won.
import { describe, expect, it } from 'vitest'
// @ts-expect-error the kit is plain JavaScript
import { reached } from '../../libraries/game/jumps.js'
// @ts-expect-error the kit is plain JavaScript
import { solvable } from '../../libraries/game/pushes.js'

const NUMBERS = { gravity: 2200 / 64, power: 850 / 64, speed: 300 / 64, jumps: 1, half: 0.27, tall: 1.07 }
function get(map: string, more = {}) {
  const rows = map.split('\n').slice(1, -1)
  const wide = Math.max(...rows.map((r) => r.length))
  const find = (sign: string) => rows.flatMap((r, y) => (r.includes(sign) ? [{ x: r.indexOf(sign), y }] : []))[0]!
  const at = (x: number, y: number) => ({ '#': 'solid', '=': 'thin' })[rows[y]?.[x] ?? ' '] ?? null
  const there = reached({ at, wide, high: rows.length, start: find('@'), spring: (x: number, y: number) => rows[y]?.[x] === 'T', ...NUMBERS, ...more }) as Set<string>
  const flag = find('F')
  return there.has(`${flag.x},${flag.y}`)
}

describe('jumping', () => {
  it('knows which holes and steps are too much', () => {
    expect(get(`\n          \n @     F  \n####  ####\n`)).toBe(true)
    expect(get(`\n              \n @          F \n###         ##\n`)).toBe(false)
    expect(get(`\n       F\n       #\n       #\n @     #\n########\n`)).toBe(false)
    expect(get(`\n       F\n       #\n @     #\n########\n`)).toBe(true)
  })
  it('goes up through thin platforms, over springs and twice in the air', () => {
    expect(get(`\n     F  \n    === \n        \n  ==    \n @      \n########\n`)).toBe(true)
    const high = `\n       F\n       #\n       #\n       #\n       #\n @  T  #\n########\n`
    expect(get(high)).toBe(true)
    expect(get(high.replace('T', ' '))).toBe(false)
    expect(get(`\n       F\n       #\n       #\n @     #\n########\n`, { jumps: 2 })).toBe(true)
  })
  it('does not fit through a gap of one tile', () => {
    expect(get(`\n  ####  \n  ####  \n  ####  \n @     F\n########\n`)).toBe(false)
    expect(get(`\n  ####  \n  ####  \n        \n @     F\n########\n`)).toBe(true)
  })
})

describe('pushing', () => {
  const solve = (map: string) => {
    const rows = map.trim().split('\n').map((r) => r.trim())
    const find = (signs: string) => rows.flatMap((r, y) => [...r].flatMap((s, x) => (signs.includes(s) ? [[x, y]] : [])))
    return solvable({ walls: (x: number, y: number) => (rows[y]?.[x] ?? 'W') === 'W', hero: find('@')[0], boxes: find('bB'), targets: find('xB') })
  }
  it('finds out whether every box gets home', () => {
    expect(solve('WWWWW\nW@bxW\nWWWWW')).toBe(true)
    expect(solve('WWWWWW\nW@.bxW\nW.b..W\nW..x.W\nWWWWWW')).toBe(true)
    expect(solve('WWWWWW\nWb.@xW\nW....W\nWWWWWW')).toBe(false)
    expect(solve('WWWWWWW\nW@b.bxW\nWWWWWWW')).toBe(false)
  })
})
