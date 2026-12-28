import { expect, test } from 'vitest'
import { SPRITES } from '../../libraries/sprites/set'
import { swapOf } from './numbers'
import { drawingOf, isGame, madeIn, usesIn, withPicture } from './pictures'
import { drawn, EMPTY, filled, nameFrom, type Drawing } from './pixels'

const KIT = `<!doctype html>
<title>Coin Hop</title>
<script src="game-kit.js"></script>
<script>
makeGame({
  kind: 'jump',
  looks: { back: '#a5d8ff', hero: 'knight', enemy: 'slime purple', coin: '🍒' },
  pieces: { T: { name: 'treasure', look: 'gem', touch(game, me) { game.remove(me) } } },
  levels: ['ready'],
})
</script>`
const PLAIN = `<canvas id="c"></canvas>
<script src="./ready-sprites.js"></script>
<script>
const pen = c.getContext('2d')
addEventListener('keydown', () => {
  pen.drawImage(sprite('knight'), 0, 0, 32, 32)
  pen.drawImage(sprite("slime", "purple"), 32, 0, 32, 32)
  pen.drawImage(sprite.walk('knight')[1], 64, 0)
})
</script>`
const OLD = `<canvas id="c"></canvas>
<script>
addEventListener('keydown', go)
</script>`
const ready = (name: string, colour?: string): Drawing => { const s = SPRITES.get(name)!; return { name, colour: colour ?? s.colour, rows: s.rows } }
const FROG: Drawing = { name: 'frog', colour: 'green', rows: drawn(EMPTY, [3, 5], [6, 5], '2', true) }

test('a game says who looks like what', () => {
  expect(usesIn(KIT).map((u) => [u.name, u.look, u.at])).toEqual([['back', '#a5d8ff', 'looks'], ['hero', 'knight', 'looks'], ['enemy', 'slime purple', 'looks'], ['coin', '🍒', 'looks'], ['treasure', 'gem', 'piece']])
  expect(usesIn(PLAIN).map((u) => [u.look, u.at])).toEqual([['knight', 'drawn'], ['slime purple', 'drawn']])
  expect([KIT, PLAIN, OLD, '<p>keyup</p>'].map(isGame)).toEqual([true, true, true, false])
  expect(usesIn(OLD)).toEqual([])
  expect(drawingOf('slime purple', new Map())).toMatchObject({ name: 'slime', colour: 'purple' })
  expect(['#a5d8ff', '🍒'].map((l) => drawingOf(l, new Map()))).toEqual([null, null])
})

test('a ready sprite only changes the word for it', () => {
  const uses = usesIn(KIT)
  const as = (name: string, d: Drawing) => withPicture(KIT, d, uses.find((u) => u.name === name))!
  expect(as('hero', ready('mage'))).toBe(KIT.replace("hero: 'knight'", "hero: 'mage'"))
  expect(as('enemy', ready('dragon', 'blue'))).toBe(KIT.replace("'slime purple'", "'dragon blue'"))
  expect(as('treasure', ready('chest'))).toBe(KIT.replace("look: 'gem'", "look: 'chest'"))
  const [knight, slime] = usesIn(PLAIN)
  expect(withPicture(PLAIN, ready('king'), knight)).toBe(PLAIN.replaceAll("'knight'", "'king'"))
  expect(withPicture(PLAIN, ready('bat', '#ff0000'), slime)).toBe(PLAIN.replace('"slime", "purple"', '"bat", "#ff0000"'))
})

test('one drawn by hand goes in front of the game, and is found there again', () => {
  for (const code of [KIT, PLAIN]) {
    const after = withPicture(code, FROG, usesIn(code)[1])!
    expect(after).toContain("<script>\nsprite.make('frog', `\n................\n")
    expect(madeIn(after).get('frog')).toEqual({ name: 'frog', colour: 'green', rows: FROG.rows })
    const use = usesIn(after).find((u) => u.look === 'frog')!
    expect(drawingOf(use.look, madeIn(after))).toEqual({ ...FROG, own: undefined })
    // changed again, it stays the only one
    const again = withPicture(after, { ...FROG, colour: 'red', own: { z: '#123456' } }, use)!
    expect(again.match(/sprite\.make\(/g)).toHaveLength(1)
    expect(again).toContain("`, 'red', { 'z': '#123456' })")
    expect(madeIn(again).get('frog')?.own).toEqual({ z: '#123456' })
  }
  // a name of two words is one name
  const two = withPicture(KIT, { ...FROG, name: 'my-frog' }, usesIn(KIT)[1])!
  expect(drawingOf('my-frog purple', madeIn(two))).toMatchObject({ name: 'my-frog', colour: 'purple' })
  // a knight of one's own, and then the ready one again
  const mine = withPicture(KIT, { ...ready('knight'), rows: filled(ready('knight').rows, [0, 0], '2', false) }, usesIn(KIT)[1])!
  expect(mine).toContain("sprite.make('knight'")
  expect(withPicture(mine, ready('knight'), usesIn(mine)[1])!.replace('<script>\n\n', '<script>\n')).toBe(KIT)
})

test('a game that has no sprites yet gets the library with the first one', () => {
  expect(withPicture(OLD, FROG)).toMatch(/^<canvas id="c"><\/canvas>\n<script src="ready-sprites\.js"><\/script>\n<script>\nsprite\.make\('frog', /)
  expect(withPicture(OLD, ready('knight'))).toBe(OLD)
  expect(withPicture('<p>no script</p>', FROG)).toBeNull()
})

test('new lines are a change that finds its place', () => {
  const after = withPicture(KIT, FROG)!
  const { find, put } = swapOf(KIT, after)!
  expect(KIT.split(find)).toHaveLength(2)
  expect(KIT.replace(find, () => put)).toBe(after)
  expect(swapOf('a\nb\nb', 'a\nb\nb\nb')).toEqual({ find: 'b\nb', put: 'b\nb\nb' })
  expect(swapOf('a\nx\nb\nx', 'a\nx\nb\ny')).toEqual({ find: 'b\nx', put: 'b\ny' })
  expect(swapOf('a', 'a')).toBeNull()
})

test('the pen draws lines, on both sides, and fills what hangs together', () => {
  const rows = ['....', '....', '....', '....']
  expect(drawn(rows, [0, 0], [3, 3], '1', false)).toEqual(['1...', '.1..', '..1.', '...1'])
  expect(drawn(rows, [0, 0], [0, 2], '1', true)).toEqual(['1..1', '1..1', '1..1', '....'])
  // outside there is nothing
  expect(drawn(rows, [-2, 0], [1, 0], '1', false)).toEqual(['11..', '....', '....', '....'])
  const wall = ['.1..', '.1..', '.1..', '.1..']
  expect(filled(wall, [0, 0], '2', false)).toEqual(['21..', '21..', '21..', '21..'])
  expect(filled(wall, [0, 0], '2', true)).toEqual(['2122', '2122', '2122', '2122'])
  expect(filled(wall, [1, 0], '1', false)).toEqual(wall)
  expect([' My Frög! ', 'König 2', '!!'].map(nameFrom)).toEqual(['my-frog', 'konig-2', ''])
})

const SHAPES = `<canvas id="map"></canvas>
<script>
const pen = map.getContext('2d')
let hero = { x: 5, y: 5 }
class Boss { draw() { pen.fillStyle = 'crimson'; pen.fillRect(this.x, this.y, this.wide, this.high) } }
addEventListener('keydown', () => {
  pen.fillStyle = '#ffd43b'
  pen.fillRect(hero.x * 32, Math.round(hero.y) * 32, 28, 28)
  for (const e of game.enemies) {
    pen.beginPath(); pen.arc(e.x + 16, e.y + 16, e.size, 0, 7); pen.fill()
    pen.fillRect(e.x, e.y - 6, e.hp / 2, 4)
  }
  for (const c of chests) { pen.fillRect(c.x, c.y, 32, 32); pen.fillRect(c.x + 4, c.y, 20, 12) }
})
</script>`

test('in a game without sprites, whoever is one shape can become one', () => {
  // the chest has two shapes, and the bar over an enemy is no enemy
  expect(usesIn(SHAPES)).toEqual([{ name: 'boss', look: 'crimson', at: 'shape' }, { name: 'hero', look: '#ffd43b', at: 'shape' }, { name: 'enemies', look: '#ffd43b', at: 'shape' }])
  const hero = withPicture(SHAPES, ready('knight', 'blue'), usesIn(SHAPES)[1])!
  expect(hero).toContain('<script src="ready-sprites.js"></script>\n<script>')
  expect(hero).toContain("pen.drawImage(sprite('knight', 'blue'), hero.x * 32, Math.round(hero.y) * 32, 28, 28)\n")
  const both = withPicture(hero, FROG, usesIn(hero).find((u) => u.name === 'enemies'))!
  expect(both).toContain("pen.drawImage(sprite('frog'), (e.x + 16) - (e.size), (e.y + 16) - (e.size), (e.size) * 2, (e.size) * 2); pen.fill()")
  expect(both.match(/<script src="ready-sprites/g)).toHaveLength(1)
  expect(usesIn(both).map((u) => `${u.at} ${u.look}`)).toEqual(['drawn knight blue', 'drawn frog', 'shape crimson'])
})

test('a sign on a canvas gives its place to a sprite', () => {
  const game = `<canvas></canvas><script>const looks = { goblin: '👺', key: "🗝️" }; onkeydown = () => pen.fillText(looks.goblin, 1, 2)</script>`
  expect(usesIn(game)).toEqual([{ name: '👺', look: '👺', at: 'sign' }, { name: '🗝️', look: '🗝️', at: 'sign' }])
  const one = withPicture(game, ready('goblin'), usesIn(game)[0])!
  expect(one).toContain(`<script src="ready-sprites.js"></script>\n<script>\nsprite.instead({ '👺': 'goblin' })\nconst looks`)
  const two = withPicture(one, ready('key', 'red'), usesIn(one)[1])!
  expect(two).toContain(`sprite.instead({ '👺': 'goblin', '🗝️': 'key red' })`)
  expect(usesIn(two).map((u) => u.look)).toEqual(['goblin', 'key red'])
  // one drawn by hand has to be there before it takes a place
  const mine = withPicture(two, FROG, usesIn(two)[0])!
  expect(mine.indexOf('sprite.make(')).toBeLessThan(mine.indexOf('sprite.instead('))
  // words alone are no picture
  expect(usesIn(`<canvas></canvas><button>'🗝️'</button><script>onkeydown = 1</script>`)).toEqual([])
})
