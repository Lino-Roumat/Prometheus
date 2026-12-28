import { afterEach, beforeEach, expect, test, vi } from 'vitest'
import { alone, fetched, whole } from './alone'

beforeEach(() => void vi.stubGlobal('fetch', async (at: string) => new Response(`/* ${at.replace('/libraries/', '')} $& */`)))
afterEach(() => void vi.unstubAllGlobals())
const META = '<meta charset="utf-8">\n<meta name="viewport" content="width=device-width, initial-scale=1">'

test('a game that leaves Prometheus takes with it what it counts on', async () => {
  const kit = await whole('<!doctype html>\n<title>Hop</title>\n<script src="./game-kit.js"></script><script>makeGame({})</script>')
  expect(kit).toBe(`<!doctype html>\n${META}\n<script>/* phaser.js $& */</script><script>/* game-kit.js $& */</script>\n\n<title>Hop</title>\n<script>makeGame({})</script>`)
  // also when nobody wrote that it needs them
  expect(await whole(`<html><head lang="en"></head><script>sprite('bat')</script></html>`)).toBe(`<!doctype html><html><head lang="en">\n${META}\n<script>/* ready-sprites.js $& */</script>\n</head><script>sprite('bat')</script></html>`)
  expect(await whole(`<script>sound('coin')</script>`)).toContain('/* ready-sounds.js $& */')
  expect(await whole(`<script>touchKeys('a')</script>`)).toContain('/* touch-keys.js $& */')
  // a page of another kind is what was written
  for (const page of ['<script>let a = 1</script>', '<script src="https://cdn.jsdelivr.net/npm/chart.js"></script>']) expect(await whole(page)).toBe(page)
})

test('a game that is shared has other libraries inside too, its name and its picture', async () => {
  const page = `<!DOCTYPE html><html><head><meta charset="utf-8"><script src="https://unpkg.com/three@0.128.0/build/three.min.js"></script></head><body><header>Hi</header></body></html>`
  const shared = await alone(page, { title: 'Cave <1>', icon: 'data:image/png;base64,AA' })
  expect(shared).toContain('<title>Cave &lt;1></title>\n<link rel="icon" href="data:image/png;base64,AA">\n<script>window.__prometheus = { libraries: {}, alone: true }</script>\n<script>/* three.js $& */</script><script>__prometheus.oldThree()</script>')
  expect(shared.match(/charset/g)).toHaveLength(1)
  expect(shared).not.toContain('unpkg')
  expect(await alone('<!doctype html><meta charset="utf-8"><meta name="viewport" content="a"><title>A</title>')).toBe('<!doctype html><meta charset="utf-8"><meta name="viewport" content="a"><title>A</title>')
})

test('what a game still fetches is told', () => {
  const page = `<link href="https://fonts.googleapis.com/css2?family=Inter" rel="stylesheet"><script src="game-kit.js"></script>
<img src="hero.png"><img src="data:image/png;base64,AA"><style>body { background: url('https://www.pics.org/a.png') }</style>
<script>const a = new Audio('https://sounds.net/x.mp3'); b.src = "enemy.png"; this.load.image('sky', 'assets/sky.png'); go('level.one'); c.src = \`\${name}.png\`</script>`
  expect(fetched(page)).toEqual({ sites: ['pics.org', 'sounds.net'], files: ['hero.png', 'enemy.png', 'assets/sky.png'] })
  expect(fetched('<a href="https://a.org">a</a><script>makeGame({})</script>')).toEqual({ sites: [], files: [] })
})

test('missing files and malformed addresses stay visible beside responsive images', () => {
  expect(fetched('<img src="hero file.png">')).toEqual({ sites: [], files: ['hero file.png'] })
  expect(fetched(`<img src="https://" srcset="data:image/png;base64,AA 1x, //pics.example/b.png 2x">
    <source srcset='small.png, big.png 2x'><img src="https://[bad">
    <link imagesrcset="https://pics.example/c.png 3x">`)).toEqual({
    sites: ['pics.example'], files: ['https://', 'https://[bad', 'small.png', 'big.png'],
  })
})

test('only modules and assets left outside the bundle need a warning', async () => {
  const page = `<script src="game-kit.js"></script><img src="data:image/png;base64,AA">
    <script type="module">import { Scene } from "https://esm.sh/three"</script>`
  expect(fetched(page)).toEqual({ sites: [], files: [] })
  expect(await alone(page)).toContain('/* three.js')
  expect(fetched(`<script type="importmap">{"imports":{"level":"https://maps.example/a.js"}}</script>
    <script type="module">import { map } from "https://example.org/levels.js"
    import 'level'; export * from "./local.js"; import("https://cdn.example/extra")</script>`)).toEqual({
    sites: ['example.org', 'maps.example', 'cdn.example'], files: ['./local.js'],
  })
})
