import { expect, test } from 'vitest'
import { levelOf, levelsOf, troubleIn } from '../../libraries/kit/levels'
import { slidersOf } from '../../libraries/kit/numbers'
import { LETTERS } from '../../libraries/kit/ready'
import { READY_LEVELS } from '../../libraries/kit/ready-levels'
import { whyLost } from '../../libraries/kit/winnable'
import { changed, swapsOf } from '../panel/edits'
import { asNumbers, swapOf, withNumbers, written, type Numbers } from './numbers'
import { pageOf, pictureOf, STARTERS } from './starters'

/** What stands in a page once the answer was read, the same way as an answer of a model. */
function kept(page: string, numbers: Numbers): string | null {
  const after = withNumbers(page, numbers)
  const swap = after && swapOf(page, after)
  return swap && changed(page, swapsOf(written(swap), true)!)
}

test('a level is drawn with letters, and what is wrong with it is said', () => {
  const level = levelOf(`
    ..o
    H..o
    ####
  `)
  expect([level.wide, level.high, level.cells[0]]).toEqual([4, 3, ['.', '.', 'o', '.']])
  expect(troubleIn([level], LETTERS)).toEqual({ words: [], good: [level] })
  const strange = troubleIn([level, levelOf('H.Q')], LETTERS)
  expect(strange.words.join()).toContain('Level 2 has the letter "Q"')
  expect(strange.good).toHaveLength(2)
  // one without a hero is left out, and the others can be played
  expect(troubleIn([levelOf('...'), level], LETTERS)).toEqual({ words: ['Level 1 has no hero. Draw exactly one H.'], good: [level] })
})

test('levels come with the kit, or are drawn in one of several ways', () => {
  const ready = ['H.D', 'HoD']
  const two = [levelOf('H.D'), levelOf('HoD')]
  expect(levelsOf(undefined, ready)).toEqual(two)
  expect(levelsOf(['ready', '\n  .o.\n  H.D\n'], ready)).toEqual([...two, levelOf('.o.\nH.D')])
  // a small model wrote each line as a text of its own
  expect(levelsOf(['ready', '.o.', 'H.D', '###'], ready)).toEqual([...two, levelOf('.o.\nH.D\n###')])
  expect(levelsOf([['H.D'], ['HoD'], '...\n...', ''], [])).toEqual(two)
})

test('a level that nobody can win is found, and no other', () => {
  const why = (kind: string, drawn: string) => whyLost(levelOf(drawn), kind)
  expect(why('above', '#####\n#H.D#\n#####')).toBe('')
  expect(why('above', '######\n#H.#D#\n######')).toContain('the door D')
  expect(why('above', '#######\n#HD#K##\n#######')).toContain('the key K')
  expect(why('above', '#####\n#H#o#\n#####')).toContain('the coins o')
  // a piece of its own may be a way through
  expect(why('above', '######\n#H.#D#\n#T...#\n######')).toBe('')
  expect(why('jump', 'H.#D')).toBe('')
  expect(why('puzzle', '######\n#HB.x#\n######')).toBe('')
  expect(why('puzzle', '######\n#BH.x#\n######')).toContain('can’t all be pushed')
  expect(why('puzzle', '#######\n#HB.xx#\n#######')).toContain('2 places x and only 1 boxes')
  // two boxes in a narrow way: the first one has to go into the side way
  expect(why('puzzle', '########\n#HB...x#\n####.###\n########')).toBe('')
  expect(why('puzzle', '#######\n#..#..#\n#.HB.x#\n#.B..##\n#..x..#\n#######')).toBe('')
})

test('each number gets a slider with ends that make sense', () => {
  const [speed, wind, luck] = slidersOf({ speed: 900, windPower: [2, 0, 10], luck: 0.5, broken: NaN })
  expect(speed).toMatchObject({ label: 'Speed', was: 900, least: 40, most: 900 })
  expect(wind).toMatchObject({ label: 'Wind power', least: 0, most: 10, step: 1 })
  expect(luck).toMatchObject({ least: 0, most: 1.5 })
  expect(slidersOf({ a: 0, b: -5 }).map((s) => [s.least, s.most])).toEqual([[0, 10], [-15, 0]])
})

test('the games to begin with are whole, and their cards show them', () => {
  for (const kind of STARTERS) {
    const page = pageOf(kind)
    const levels = [...page.matchAll(/`([^`]*)`/g)].map((m) => levelOf(m[1]!))
    expect(troubleIn(levels, LETTERS), kind).toEqual({ words: [], good: levels })
    expect(levels.map((l) => whyLost(l, kind)).join(''), kind).toBe('')
    // the same ones come with the kit
    expect(READY_LEVELS[kind].map(levelOf)).toEqual(levels)
    const { squares, back } = pictureOf(kind)
    expect(back).toMatch(/^(?:#|floor )/)
    expect(squares.filter((s) => s.name === 'hero')).toHaveLength(1)
  }
})

test('numbers from the sliders go into the code, and nothing else changes', () => {
  const page = pageOf('jump')
  const speed = Number(/speed: (\d+)/.exec(page)![1])
  const after = kept(page, { speed: [speed, 345] })!
  expect(after).toBe(page.replace(`speed: ${speed}`, 'speed: 345'))
  // a number of the kit that the code never named, and one with its own ends
  expect(kept('makeGame({\n  numbers: { speed: 200, wind: [2, 0, 9] },\n})', { wind: [2, 7], lives: [3, 5] })).toBe('makeGame({\n  numbers: { lives: 5, speed: 200, wind: [7, 0, 9] },\n})')
  expect(kept('<script>\nmakeGame({\n  title: "x",\n})', { lives: [3, 5] })).toContain('makeGame({ numbers: { lives: 5 },')
  expect(kept('const n = tune({ enemySpeed: 1.5 })\nlet enemySpeed = 1.5', { enemySpeed: [1.5, 2] })).toBe('const n = tune({ enemySpeed: 2 })\nlet enemySpeed = 1.5')
  // the same line twice: the right one changes
  expect(kept('a\n{ speed: 1 }\ntune(\n{ speed: 1 }\n)', { speed: [1, 2] })).toBe('a\n{ speed: 1 }\ntune(\n{ speed: 2 }\n)')
})

test('without a clear place for them the code stays as it is', () => {
  expect(withNumbers('tune({ speed: fast })', { speed: [100, 200] })).toBeNull()
  expect(withNumbers('tune({ speed: 150 })', { speed: [100, 200] })).toBeNull()
  expect(withNumbers('let speed = 100', { speed: [100, 200] })).toBeNull()
})

test('a page can only say numbers that look like numbers', () => {
  expect(asNumbers({ speed: [1, 2] })).toEqual({ speed: [1, 2] })
  for (const no of [null, [], 'x', { speed: 2 }, { speed: [1, Infinity] }, { speed: ['1', 2] }, { 'a b': [1, 2] }, { 'x: 1, y': [1, 2] }]) expect(asNumbers(no)).toBeNull()
})
