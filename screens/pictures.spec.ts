// The pictures Prometheus takes of a game, and what it measures in them. Each page here is fine or broken for a person who
// looks at it, and the fine ones once sent a model off to repair them.
import { readFileSync } from 'node:fs'
import { expect, test, type Page } from 'playwright/test'

const own = (name: string) => readFileSync(new URL(`../core/src/eyes/${name}`, import.meta.url), 'utf8')
declare const __prometheus: { games: unknown[]; draw: () => Promise<{ pen: CanvasRenderingContext2D; by: number }>; shoot: () => Promise<{ wrong: string[] }> }

test.use({ viewport: { width: 800, height: 600 } })
async function show(page: Page, style: string, body: string) {
  await page.setContent(`<!doctype html><html><head><style>body { margin: 0; background: #14101c; color: #eee; font: 16px sans-serif }\n${style}</style></head><body>${body}</body></html>`)
  await page.evaluate('window.__prometheus = {}')
  for (const name of ['camera.js', 'measure.js']) await page.evaluate(own(name))
}
const wrong = (page: Page) => page.evaluate(async () => (await __prometheus.shoot()).wrong)
/** The colour of its picture at the middle of this element. */
const at = (page: Page, what: string) => page.evaluate(async (what) => {
  const { left, top, width, height } = document.querySelector(what)!.getBoundingClientRect()
  const { pen, by } = await __prometheus.draw()
  return [...pen.getImageData((left + width / 2) * by, (top + height / 2) * by, 1, 1).data].slice(0, 3)
}, what)
const GOLD = [255, 212, 59]

test('what stays in its place in the window is there in the picture too', async ({ page }) => {
  await show(page, '.bar { position: fixed; background: #ffd43b } #low { inset: auto 0 0 0; height: 10px } #high { top: 0; right: 0; width: 60px; height: 10px }', '<p style="margin: 24px">You are in a small town.</p><i class="bar" id="low"></i><i class="bar" id="high"></i>')
  expect(await at(page, '#low')).toEqual(GOLD)
  expect(await at(page, '#high')).toEqual(GOLD)
})

test('a message that moves in is drawn where it has come to', async ({ page }) => {
  // as wide as a part of the window, and everything about it changes slowly
  await show(page, '#said { position: fixed; left: 50%; bottom: 20px; transform: translate(-50%, 0); max-width: min(520px, 90vw); padding: 12px; background: #ffd43b; color: #ffd43b; transition: .2s }', '<div id="said">You bought a potion for 10 gold.</div>')
  const wide = await page.evaluate(async () => {
    const { pen, by } = await __prometheus.draw()
    const { left, right, top, bottom } = document.querySelector('#said')!.getBoundingClientRect()
    return [left + 4, right - 4].map((x) => [...pen.getImageData(x * by, ((top + bottom) / 2) * by, 1, 1).data].slice(0, 3))
  })
  expect(wide).toEqual([GOLD, GOLD])
  // it came in long ago
  await show(page, '#box { width: 90px; height: 90px; background: #ffd43b; opacity: 0; animation: in .2s forwards } @keyframes in { to { opacity: 1; transform: translateX(200px) } }', '<div id="box"></div>')
  await page.waitForTimeout(500)
  expect(await at(page, '#box')).toEqual(GOLD)
})

test('words behind a window or scrolled out of their box are fine', async ({ page }) => {
  const lines = Array.from({ length: 20 }, (_, n) => `<p>You hit the slime for ${n} points</p>`).join('')
  await show(page, '#over { position: fixed; inset: 0; background: #000e; display: grid; place-content: center } #over.off { display: none } #log { height: 60px; overflow: auto } #below { height: 400px; background: #222 }', `<h1>Ember Road</h1><button>Strike</button><div id="log">${lines}</div><div id="below"></div><div id="over"><h2>You lost</h2></div>`)
  expect(await wrong(page)).toEqual([])
  await page.evaluate(() => document.querySelector('#over')!.classList.add('off'))
  expect(await wrong(page)).toEqual([])
})

test('words that nobody can read are still found', async ({ page }) => {
  const layer = '<div style="position: fixed; inset: 0; pointer-events: none"></div>'
  await show(page, '#hp { color: #1a1624; pointer-events: none }', `<h1>Dungeon</h1><div id="hp">HP 10 and Gold 0</div>${layer}`)
  expect(await wrong(page)).toEqual([expect.stringContaining('The words "HP 10 and Gold 0" can\'t be read')])
  // also those of the window on top
  await show(page, '#over { position: fixed; inset: 0; background: #000 } #over h2 { color: #0a0a0a }', '<h1>Dungeon</h1><div id="over"><h2>You lost the game</h2></div>')
  expect(await wrong(page)).toEqual([expect.stringContaining('You lost the game')])
})

test('figures behind a dark window are fine, and hidden ones are found', async ({ page }) => {
  const game = async (colour: string, over: string) => {
    await show(page, '#over { position: fixed; inset: 0; background: rgba(16, 16, 22, .9) }', `<canvas width="600" height="400"></canvas>${over}`)
    await page.evaluate((colour) => {
      const canvas = document.querySelector('canvas')!, pen = canvas.getContext('2d')!
      for (const [c, x, y, w, h] of [['#1b1230', 0, 0, 600, 400], ['#eee', 20, 20, 40, 10], [colour, 300, 200, 32, 32]] as const) {
        pen.fillStyle = c
        pen.fillRect(x, y, w, h)
      }
      const hero = { name: 'hero', visible: true, alpha: 1, piece: {}, getBounds: () => ({ x: 300, y: 200, width: 32, height: 32 }) }
      const scene = { cameras: { main: { worldView: { x: 0, y: 0 }, zoom: 1 } }, children: { list: [hero] } }
      __prometheus.games.push({ canvas, scale: { width: 600 }, scene: { getScenes: () => [scene] } })
    }, colour)
    return wrong(page)
  }
  expect(await game('#5b3a8a', '')).toEqual([])
  expect(await game('#5b3a8a', '<div id="over"></div>')).toEqual([])
  expect(await game('#1d1433', '')).toEqual([expect.stringContaining('The hero can hardly be seen')])
})

test('a value that is missing is found where the person would read it', async ({ page }) => {
  await show(page, '#off { display: none }', '<h1>Dungeon</h1><p id="hp">HP: undefined/10</p>')
  expect(await wrong(page)).toEqual(['It says "HP: undefined/10", because a value is missing there.'])
  await show(page, '#off { display: none }', '<h1>Undefined Realms</h1><p>Nan is your guide. An undefinedness lies here.</p><p id="off">NaN</p>')
  expect(await wrong(page)).toEqual([])
})
