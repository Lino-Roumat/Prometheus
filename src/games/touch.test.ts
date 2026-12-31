import { expect, test } from 'vitest'
import { withLibraries } from '../panel/libraries'
import { forFingers, keysIn, withTouch } from './touch'

test('the keys of a game are read the way models write them', () => {
  const keys: [string, string[]][] = [
    [`addEventListener('keydown', (e) => { if (e.key === 'ArrowRight') hero.x++; if (e.key === "ArrowLeft") hero.x--; if (e.key === ' ') jump() })`, ['ArrowLeft', 'ArrowRight', ' ']],
    [`switch (e.key.toLowerCase()) { case 'arrowup': case 'w': go(0, -1); break; case 'p': drink(); break; case 'gold': pay() }`, ['w', 'ArrowUp', 'p'].sort()],
    [`if (keys['KeyA'] || keys["ArrowLeft"]) x--; if (keys.KeyD || keys.ArrowRight) x++; if (keys.Space) shoot()`, ['ArrowLeft', 'ArrowRight', ' ']],
    [`const go = { ArrowUp: [0, -1], ArrowDown: [0, 1], ArrowLeft: [-1, 0], ArrowRight: [1, 0] }[e.key]; if (['e', 'Enter'].includes(e.key)) open()`, ['ArrowLeft', 'ArrowRight', 'ArrowUp', 'ArrowDown', 'Enter', 'e']],
    [`if (e.keyCode === 37) left(); if (e.which == 65) attack()`, ['ArrowLeft', 'a']],
    [`cursors = this.input.keyboard.createCursorKeys(); if (cursors.left.isDown) a(); else if (cursors.space.isDown) b(); this.fire = this.input.keyboard.addKey(Phaser.Input.Keyboard.KeyCodes.F)`, ['ArrowLeft', ' ', 'f']],
    [`this.keys = this.input.keyboard.addKeys('W,A,S,D')`, ['a', 'd', 'w', 's']],
    [`if (e.key === 'p' || e.key === 'P') drink(); if (e.key === 'I') bag(); if (e.key === 'enter') go()`, ['Enter', 'I', 'p']],
    [`const items = { sword: 1 }; if (item.kind === 'gold') gold++`, []],
  ]
  for (const [code, all] of keys) expect(keysIn(code).sort(), code).toEqual([...all].sort())
})

test('the buttons stand at the end of the page', () => {
  const page = '<!doctype html><html><body><canvas></canvas><script>go("</body>")</script>\n</body></html>'
  const buttons = `<script src="touch-keys.js"></script>\n<script>touchKeys('ArrowLeft', 'Space')</script>\n`
  expect(withTouch(page, ['ArrowLeft', ' '])).toBe(page.replace('</body></html>', `${buttons}</body></html>`))
  expect(withTouch('<canvas></canvas>', ['ArrowLeft', ' '])).toBe(`<canvas></canvas>\n${buttons}`)
  expect(withTouch(page, [])).toBeNull()
  expect(withLibraries(`<script>touchKeys('a')</script>`).marks).toBe('<script library="touch-keys"></script>')
  expect(withLibraries(buttons).marks).toBe('<script library="touch-keys"></script>')
})

test('a game that only listens to keys is none for a phone', () => {
  const keys = "addEventListener('keydown', go)"
  expect([keys, `${keys}; addEventListener('touchstart', go)`, `${keys}; touchKeys('a')`, 'onpointerdown = go', 'onclick = go', 'this.input.keyboard.createCursorKeys()'].map(forFingers)).toEqual([false, true, true, true, true, false])
})
