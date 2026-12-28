import { expect, test } from 'vitest'
import type { Sound } from '../../libraries/sounds/set'
import { heardIn, madeSounds, withSound } from './heard'

const KIT = `<!doctype html>
<title>Coin Hop</title>
<script src="game-kit.js"></script>
<script>
makeGame({
  kind: 'jump',
  music: 'adventure',
  looks: { back: '#a5d8ff', hero: 'knight' },
  sounds: { coin: 'gem', 'big-boss': "growl low" },
  pieces: { T: { name: 'treasure', look: 'chest', sound: 'chest', touch(game, me) { game.remove(me) } }, B: { name: 'big-boss', look: 'dragon' }, F: { name: 'frog', look: '🐸' } },
  levels: ['ready'],
})
</script>`
const OLD = `<canvas id="c"></canvas>
<script>
const hero = { hp: 10, vy: 0 }
let gold = 0
function hit(foe) {
  foe.hp -= hero.attack - Math.max(foe.armor, 1)
  if (foe.hp <= 0) gold += 5
  if (hero.hp < 5) { hero.hp++; tell('Ouch') }
}
addEventListener('keydown', (e) => {
  if (e.key === ' ') hero.vy = -12;
  if (e.key === 'g') this.player.gold += 1 // found
})
const cost = (gold -= 2, gold)
for (let level = 0; level < 3; level++) hit(level)
</script>`
const LASER: Sound = [1.2, undefined, 900, 0.01]
/** The line that brings the sounds, for a file that is opened somewhere else. */
const LOADS = '<script src="ready-sounds.js"></script>\n'
const use = (code: string, name: string) => heardIn(code).find((h) => h.name === name)!

test('a game of the kit says what is heard when', () => {
  const all = Object.fromEntries(heardIn(KIT).map((h) => [h.name, [h.sound, h.at]]))
  expect(all).toMatchObject({ jump: ['jump', 'kit'], coin: ['gem', 'kit'], enemy: ['squash', 'kit'], treasure: ['chest', 'piece'], 'big-boss': ['growl low', 'kit'], frog: ['coin', 'kit'], music: ['adventure', 'music'] })
  expect(all.step).toBeUndefined()
  expect(heardIn(KIT.replace("kind: 'jump'", "kind: 'puzzle'")).some((h) => h.name === 'step')).toBe(true)
})

test('another sound only changes the word for it', () => {
  const as = (name: string, sound: string) => withSound(KIT, sound, use(KIT, name))!
  expect(as('coin', 'bell')).toBe(KIT.replace("'gem'", "'bell'"))
  expect(as('big-boss', 'zap')).toBe(KIT.replace('"growl low"', "'zap'"))
  expect(as('treasure', 'key')).toBe(KIT.replace("sound: 'chest'", "sound: 'key'"))
  expect(as('treasure', '')).toBe(KIT.replace("sound: 'chest'", "sound: 'off'"))
  expect(as('jump', 'spring')).toBe(KIT.replace(`"growl low" }`, `"growl low", jump: 'spring' }`))
  expect(as('music', 'boss')).toBe(KIT.replace("'adventure'", "'boss'"))
  expect(as('music', '')).toBe(KIT.replace("'adventure'", "''"))
  const bare = KIT.replace(/ {2}(?:sounds|music):.*\n/g, '')
  expect(withSound(bare, 'zap', use(bare, 'coin'))).toBe(bare.replace("hero: 'knight' },", "hero: 'knight' },\n  sounds: { coin: 'zap' },"))
  expect(withSound(bare, 'happy', use(bare, 'music'))).toBe(bare.replace("hero: 'knight' },", "hero: 'knight' },\n  music: 'happy',"))
  const off = KIT.replace(/sounds: \{.*\},\n/, 'sounds: false,\n')
  expect(withSound(off, 'zap', use(off, 'coin'))).toContain("sounds: { coin: 'zap' },\n")
})

test('a sound of its own stands in the code as numbers, once', () => {
  const once = withSound(KIT, 'my-laser', use(KIT, 'coin'), LASER)!
  expect(once).toContain("sound.make('my-laser', [1.2, , 900, 0.01])\n")
  expect(once).toContain("coin: 'my-laser'")
  expect(once.indexOf('sound.make')).toBeLessThan(once.indexOf('makeGame'))
  expect(madeSounds(once)).toEqual(new Map([['my-laser', LASER]]))
  const again = withSound(once, 'my-laser', use(once, 'coin'), [1, undefined, 400])!
  expect(again.match(/sound\.make/g)).toHaveLength(1)
  expect(madeSounds(again)).toEqual(new Map([['my-laser', [1, undefined, 400]]]))
  const tune: Sound = { speed: 300, higher: 2, soft: true, lead: 'c5 - e5 .' }
  const played = withSound(KIT, 'my-win', use(KIT, 'win'), tune)!
  expect(madeSounds(played)).toEqual(new Map([['my-win', tune]]))
})

test('any other game says where something happens', () => {
  expect(heardIn(OLD).map((h) => [h.at, h.name, h.sound])).toEqual([['down', 'foe.hp', ''], ['up', 'gold', ''], ['up', 'hero.hp', ''], ['jump', 'hero', ''], ['up', 'player.gold', ''], ['music', 'music', '']])
})

test('a sound stands in front of what happens, and only there', () => {
  const as = (name: string, sound: string, code = OLD) => withSound(code, sound, use(code, name))!.replace(LOADS, '')
  expect(as('foe.hp', 'hit')).toBe(OLD.replace('  foe.hp -=', "  sound('hit'); foe.hp -="))
  // both belong to the "if"
  expect(as('gold', 'coin')).toBe(OLD.replace('gold += 5', "{ sound('coin'); gold += 5 }"))
  expect(as('hero', 'jump')).toBe(OLD.replace('hero.vy = -12;', "{ sound('jump'); hero.vy = -12 }"))
  expect(as('player.gold', 'coin')).toBe(OLD.replace('this.player.gold += 1', "{ sound('coin'); this.player.gold += 1 }"))
  const twice = as('hero.hp', 'heal')
  expect(twice).toBe(OLD.replace('hero.hp++', "sound('heal'); hero.hp++"))
  expect(as('hero.hp', 'potion', twice)).toBe(twice.replace("'heal'", "'potion'"))
  expect(as('hero.hp', '', twice)).toBe(OLD)
  expect(as('gold', 'gem', as('gold', 'coin'))).toBe(as('gold', 'gem'))
  expect(withSound(OLD, 'coin', use(OLD, 'gold'))!.split(LOADS)).toHaveLength(2)
  // every change still can be read as a script
  for (const h of heardIn(OLD)) expect(() => new Function(/<script>\n([^]*)<\/script>/.exec(withSound(OLD, 'zap', h, LASER)!)![1]!)).not.toThrow()
})

test('music, and names the game has for something else', () => {
  const music = withSound(OLD, 'dungeon', use(OLD, 'music'))!
  expect(music).toContain("<script>\nmusic('dungeon')\nconst hero")
  expect(withSound(music, 'boss', use(music, 'music'))).toBe(music.replace("'dungeon'", "'boss'"))
  const own = OLD.replace('let gold', 'function sound(n) { new Audio(n).play() }\nlet gold')
  expect(withSound(own, 'coin', use(own, 'gold'))).toContain("{ readySound('coin'); gold += 5 }")
  const calls = `<script>onclick = () => { sound('coin'); go() }; onkeydown = () => sound('zap')</script>`
  expect(heardIn(calls).map((h) => [h.at, h.name])).toEqual([['played', 'coin'], ['played', 'zap'], ['music', 'music']])
  expect(withSound(calls, 'gem', use(calls, 'coin'))).toContain(calls.replace("'coin'", "'gem'"))
  expect(withSound(calls, '', use(calls, 'coin'))).toBe(calls.replace("sound('coin'); ", ''))
})
