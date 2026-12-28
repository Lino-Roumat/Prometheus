import { afterEach, expect, test, vi } from 'vitest'
import { whole } from './whole'

afterEach(() => void vi.unstubAllGlobals())

test('a game that leaves Prometheus takes with it what it counts on', async () => {
  vi.stubGlobal('fetch', async (at: string) => new Response(`/* ${at} */`))
  expect(await whole('<script src="./game-kit.js"></script><script>makeGame({})</script>')).toBe('<script>/* /libraries/phaser.js */</script>\n<script>/* /libraries/game-kit.js */</script><script>makeGame({})</script>')
  const asks = `<script src="ready-sprites.js"></script>\n<script>sprite('bat')</script>`
  const has = `<script>/* /libraries/ready-sprites.js */</script>\n<script>sprite('bat')</script>`
  expect(await whole(asks)).toBe(has)
  // also when nobody wrote that it needs them
  expect(await whole(`<script>sprite('bat')</script>`)).toBe(has)
  expect(await whole(`<script>sound('coin')</script>`)).toContain('/* /libraries/ready-sounds.js */')
  expect(await whole('<script>let a = 1</script>')).toBe('<script>let a = 1</script>')
})
