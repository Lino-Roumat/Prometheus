import { savedGame } from './game-page'
// The sprite maker: a ready sprite, one drawn by hand, and a game that had no sprites, all without a model.
import type { Locator, Page } from 'playwright/test'
import { tellPc } from './phones'
import { answer, ask, expect, test } from './run'

const panel = (page: Page) => page.getByRole('complementary', { name: 'Side panel' })
const inside = (page: Page) => panel(page).frameLocator('iframe')
const maker = (page: Page) => page.getByRole('dialog', { name: 'Sprite maker' })
const press = (where: Locator, name: string) => where.getByRole('button', { name, exact: true }).click()

/** In the middle of a pixel. */
async function at(page: Page, x: number, y: number): Promise<[number, number]> {
  const box = (await maker(page).getByRole('application').boundingBox())!
  return [box.x + ((x + 0.5) * box.width) / 16, box.y + ((y + 0.5) * box.height) / 16]
}
async function draw(page: Page, from: [number, number], to: [number, number]) {
  await page.mouse.move(...(await at(page, ...from)))
  await page.mouse.down()
  await page.mouse.move(...(await at(page, ...to)), { steps: 5 })
  await page.mouse.up()
}
/** The colours of a sprite the page of the game knows, at these pixels. */
const pixels = (page: Page, name: string, spots: [number, number][]) =>
  inside(page).locator('body').evaluate((_, [name, spots]) => {
    const pen = (window as unknown as { sprite: (name: string) => HTMLCanvasElement }).sprite(name).getContext('2d')!
    return spots.map(([x, y]) => [...pen.getImageData(x, y, 1, 1).data].join())
  }, [name, spots] as const)

test('the enemies become skeletons, and the hero gets a hat drawn by hand', async ({ page, open }) => {
  await savedGame(page, await open(''), 'Lost Key')
  await expect(inside(page).getByRole('button', { name: 'Start', exact: true })).toBeVisible()

  await press(panel(page), 'Change the sprites')
  await expect(maker(page).getByLabel('Name of the sprite for “knight”')).toHaveValue('knight')
  await expect(maker(page).getByRole('button', { name: 'Keep it in the game' })).toBeDisabled()
  await press(maker(page).getByRole('region', { name: 'In your game' }), 'slime')
  await press(maker(page), 'skeleton')
  if (process.env.SHOTS) await page.screenshot({ path: `${process.env.SHOTS}/sprite-maker.png` })
  await press(maker(page), 'Keep it in the game')
  await expect(maker(page)).toHaveCount(0)
  await expect(panel(page)).toContainText('2 of 2')
  await expect(page.locator('.bubble').last()).toHaveText('Use the sprite “skeleton” for “slime” in “Lost Key”.')
  await inside(page).getByRole('button', { name: 'Start', exact: true }).click()
  await expect.poll(() => inside(page).locator('canvas').evaluate((canvas) => {
    const expected = (window as unknown as { sprite: (name: string) => HTMLCanvasElement }).sprite('skeleton')
    const data = (canvas as HTMLCanvasElement).getContext('2d')!.getImageData(160, 0, 16, 16).data
    return data.toString() === expected.getContext('2d')!.getImageData(0, 0, 16, 16).data.toString()
  })).toBe(true)

  await press(panel(page), 'Change the sprites')
  await press(maker(page), 'Main tone')
  await draw(page, [1, 0], [1, 3])
  await press(maker(page), 'Undo')
  await expect(maker(page).getByRole('button', { name: 'Undo' })).toBeDisabled()
  await draw(page, [0, 0], [2, 0])
  await press(maker(page), 'green')
  await maker(page).getByLabel('Name of the sprite for “knight”').fill('My Knight')
  await press(maker(page), 'Keep it in the game')
  await expect(panel(page)).toContainText('3 of 3')
  await expect(inside(page).getByRole('button', { name: 'Start', exact: true })).toBeVisible()
  // on both sides, and nothing where Undo took it away
  expect(await pixels(page, 'my-knight', [[0, 0], [2, 0], [15, 0], [1, 3]])).toEqual(['70,185,92,255', '70,185,92,255', '70,185,92,255', '0,0,0,0'])
  await press(panel(page), 'Change the sprites')
  await expect(maker(page).getByLabel('Name of the sprite for “my-knight”')).toHaveValue('my-knight')
  await expect(maker(page).getByRole('region', { name: 'Ready sprites' }).getByRole('button', { name: 'my-knight', exact: true })).toHaveAttribute('aria-pressed', 'true')
})

test('it is drawn with the keys too', async ({ page, open }) => {
  await open('strata')
  await ask(page, 'Write this:\n```html Dots\n<title>Dots</title><script src="ready-sprites.js"></script>\n<script>onkeydown = () => document.body.append(sprite(\'coin\'))</script>\n```')
  await press(panel(page), 'Change the sprites')
  await press(maker(page), 'Begin with an empty one')
  await expect(maker(page).getByRole('button', { name: 'Keep it in the game' })).toBeDisabled()
  await maker(page).getByRole('application').press('ArrowUp')
  await maker(page).getByRole('application').press('Space')
  await press(maker(page), 'Keep it in the game')
  await expect(panel(page)).toContainText('2 of 2')
  expect(await pixels(page, 'my-sprite', [[8, 7], [7, 7], [8, 8]])).toEqual(['216,64,74,255', '216,64,74,255', '0,0,0,0'])
})

/** The way models write one without any pieces. */
const DUNGEON = `<!doctype html><title>Tiny RPG</title><canvas id="map" width="320" height="320"></canvas>
<script>
const pen = map.getContext('2d')
const hero = { x: 2, y: 3 }, foes = [{ x: 6, y: 6, look: '👺' }]
function draw() {
  pen.clearRect(0, 0, 320, 320)
  pen.fillStyle = '#ffd43b'
  pen.fillRect(hero.x * 32, hero.y * 32, 32, 32)
  pen.font = '26px sans-serif'
  for (const f of foes) pen.fillText(f.look, f.x * 32, f.y * 32 + 26)
}
addEventListener('keydown', (e) => { if (e.key === 'ArrowRight') hero.x++; draw() })
draw()
</script>`

test('a game without sprites, among the files of a project, gets them without a model', async ({ page, open }) => {
  const address = await open('strata')
  await page.getByRole('navigation', { name: 'Main' }).getByRole('button', { name: 'Projects', exact: true }).click()
  await page.getByRole('button', { name: 'New project' }).first().click()
  await page.getByRole('dialog').getByLabel('Name').fill('Tiny RPG')
  await page.getByRole('dialog').getByRole('button', { name: 'Create' }).click()
  await page.locator('aside input[type=file]').setInputFiles([{ name: 'tiny-rpg.html', mimeType: 'text/plain', buffer: Buffer.from(DUNGEON) }])
  await ask(page, 'Use: show_project_file {"name":"tiny-rpg.html"}')
  await expect(answer(page).getByRole('button', { name: 'Copy answer' })).toBeAttached({ timeout: 15_000 })

  await press(panel(page), 'Change the sprites')
  await expect(maker(page).getByLabel('Name of the sprite for “Hero”')).toHaveValue('knight')
  await press(maker(page), 'Keep it in the game')
  await expect(panel(page)).toContainText('2 of 2')
  await press(panel(page), 'Change the sprites')
  await press(maker(page), '👺')
  await expect(maker(page).getByLabel('Name of the sprite for “👺”')).toHaveValue('goblin')
  await press(maker(page), 'Keep it in the game')
  await expect(panel(page)).toContainText('3 of 3')
  const [project] = await tellPc<{ files: { id: string }[] }[]>(address, 'call', 'projects', {})
  const words = await tellPc<string>(address, 'call', 'file_words', { id: project!.files[0]!.id })
  expect(words).toContain("pen.drawImage(sprite('knight'), hero.x * 32, hero.y * 32, 32, 32)")
  expect(words).toContain("sprite.instead({ '👺': 'goblin' })")
  // the green of a goblin, where the red face was
  await expect.poll(() => inside(page).locator('canvas').evaluate((c: HTMLCanvasElement) => {
    const all = c.getContext('2d')!.getImageData(192, 192, 32, 32).data
    return all.some((_, i) => i % 4 === 0 && all[i] === 70 && all[i + 1] === 185 && all[i + 2] === 92)
  })).toBe(true)
  if (process.env.SHOTS) await page.screenshot({ path: `${process.env.SHOTS}/sprites-old.png` })
})
