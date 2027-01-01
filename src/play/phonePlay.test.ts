import { expect, test } from 'vitest'
import type { Step } from '../types'
import { appsIn, mobilePlay } from './steps'
import { phonePage } from './phonePage'

const step = (shown: object): Step => ({
  id: 'play', state: 'done', tool: 'show_app', round: 1, bodyAt: 0, thinkingAt: 0, totalMs: null, shown,
})

test('only offered offline HTML pages can use phone Play', () => {
  expect(mobilePlay(step({ page: 'game/index.HTML', internet: false }))).toBe(true)
  for (const shown of [{ command: 'python game.py' }, { page: 'http://localhost:3000/index.html', command: 'node server.js' },
    { page: 'index.html', internet: true }, { page: 'main.py' }, { page: 'index.html', command: 'node game.js' }]) {
    expect(mobilePlay(step(shown))).toBe(false)
  }
  expect(mobilePlay({ ...step({ page: 'index.html' }), state: 'failed' })).toBe(false)
})

test('the mobile preview adds detected keyboard controls without changing source', () => {
  const html = '<body><script>addEventListener("keydown", e => { if(e.key === "ArrowRight") run() })</script></body>'
  const { page, needsTouch } = phonePage(html)
  expect(page).toContain('<script library="touch-keys"></script>')
  expect(page).toContain("touchKeys('ArrowRight')")
  expect(page).toContain('__prometheus.begin({})')
  expect(needsTouch).toBe(false)
  expect(html).not.toContain('touchKeys')
})

test('existing touch games and games without detectable keys are not rewritten', () => {
  const touched = phonePage('<script>addEventListener("pointerdown", go); addEventListener("keydown", go)</script>')
  expect(touched.page).not.toContain('touchKeys(')
  expect(touched.needsTouch).toBe(false)
  const unknown = phonePage('<script>addEventListener("keydown", go)</script>')
  expect(unknown.needsTouch).toBe(true)
})

test('unsupported linked assets get a warning instead of silently appearing complete', () => {
  expect(phonePage('<img src="tiles.png">').missingFiles).toBe(true)
  expect(phonePage('<img src="data:image/png;base64,abc">').missingFiles).toBe(false)
})

test('chat cards distinguish pages with the same title and keep the latest name for a page', () => {
  const a = step({ name: 'Boat', page: 'a/index.html' })
  const b = step({ name: 'Boat', page: 'b/index.html' })
  const renamed = step({ name: 'Sail', page: 'a/index.html' })
  expect(appsIn([a, b, renamed])).toEqual([renamed, b])
})
