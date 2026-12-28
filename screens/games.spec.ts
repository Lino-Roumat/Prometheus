import { readFileSync } from 'node:fs'
import type { Page } from 'playwright/test'
import { answer, ask, expect, pickModel, test } from './run'

const panel = (page: Page) => page.getByRole('complementary', { name: 'Side panel' })
const frame = (page: Page) => page.frames().find((f) => f.parentFrame() && /preview|:\d+\//.test(f.url()))!
const ready = (kind: string) => readFileSync(`core/src/games/ready/${kind}.html`, 'utf8')

async function play(page: Page, kind: string) {
  await ask(page, `Write this:\n\`\`\`html\n${ready(kind)}\n\`\`\``)
  await expect(answer(page).getByRole('button', { name: 'Copy answer' })).toBeVisible({ timeout: 15_000 })
  await expect.poll(() => run<number>(page, "typeof get === 'function' ? ['hero', 'ship'].flatMap((t) => get(t)).length : 0"), { timeout: 10_000 }).toBe(1)
}
/** Inside the game, where the kit put its functions. */
const run = async <T>(page: Page, code: string) => frame(page).evaluate((c) => (0, eval)(c) as T, code)
const time = (page: Page) => run<number>(page, 'time()')

for (const kind of ['jump', 'explore', 'puzzle', 'space'])
  test(`a ready game plays in a chat: ${kind}`, async ({ page, open }) => {
    await open('strata')
    await play(page, kind)
    await expect(panel(page)).not.toContainText('doesn’t work')
    await expect(panel(page)).not.toContainText('blocked here')
    const before = await time(page)
    await expect.poll(() => time(page)).toBeGreaterThan(before)
    // every level can be won, and everything in it can be reached
    expect(await run(page, '__prometheus.problems()')).toEqual([])
  })

test('a game stands still, goes on, begins again and fills the screen', async ({ page, open }) => {
  await open('strata')
  await play(page, 'jump')
  await panel(page).getByRole('button', { name: 'Pause' }).click()
  await page.waitForTimeout(150)
  const [still, at] = [await time(page), await run<number>(page, 'performance.now()')]
  // it hears nothing meanwhile
  await panel(page).locator('iframe').click()
  await page.keyboard.press('Space')
  await page.waitForTimeout(400)
  expect(await time(page)).toBe(still)
  expect(await run(page, 'performance.now()')).toBe(at)
  await panel(page).getByRole('button', { name: 'Play on' }).click()
  await expect.poll(() => time(page)).toBeGreaterThan(still)
  // as if no time had passed
  expect(await run<number>(page, 'performance.now()')).toBeLessThan(at + 400)

  // the keys go to the game without a click on it
  const x = await run<number>(page, "get('hero')[0].pos.x")
  await page.keyboard.down('ArrowRight')
  await expect.poll(() => run<number>(page, "get('hero')[0].pos.x")).toBeGreaterThan(x + 30)
  await page.keyboard.up('ArrowRight')

  await panel(page).getByRole('button', { name: 'Fill the whole screen' }).click()
  const box = () => page.locator('.page').boundingBox()
  expect(await box()).toEqual({ x: 0, y: 0, width: 1440, height: 900 })
  // the same game goes on, it was not opened again
  expect(await run<number>(page, "get('hero')[0].pos.x")).toBeGreaterThan(x + 30)
  await page.keyboard.press('Escape')
  await expect.poll(async () => (await box())!.width).toBeLessThan(900)
  expect(await run<number>(page, "get('hero')[0].pos.x")).toBeGreaterThan(x + 30)

  await panel(page).getByRole('button', { name: 'Start the game again' }).click()
  await expect.poll(() => run<number>(page, "get('hero')[0]?.pos.x ?? -1").catch(() => -1)).toBe(x)
})

test('pointing at something in a game tells the model what it is', async ({ page, open }) => {
  await open('strata')
  await play(page, 'jump')
  await panel(page).getByRole('button', { name: 'Change something in it' }).click()
  await page.waitForTimeout(150)
  const still = await time(page)
  const at = await run<{ x: number; y: number }>(page, "(() => { const h = toScreen(get('hero')[0].pos), c = document.querySelector('canvas').getBoundingClientRect(), by = Math.min(c.width / width(), c.height / height()); return { x: c.x + (c.width - width() * by) / 2 + h.x * by, y: c.y + (c.height - height() * by) / 2 + h.y * by } })()")
  await panel(page).locator('iframe').click({ position: at })
  await expect(panel(page).locator('.chip')).toHaveText('The hero')
  expect(await time(page)).toBe(still)
  await panel(page).getByRole('textbox', { name: 'What should change' }).fill('Make it faster')
  await panel(page).getByRole('button', { name: 'Change it' }).click()
  await expect(page.getByRole('article').last()).toContainText('sprite "hero"')
  await expect(page.getByRole('article').last()).toContainText('It is the sign "@" of the map, in its row')
})

const swap = (find: string, put: string) => `\`\`\`html\n<<<<<<< SEARCH\n${find}\n=======\n${put}\n>>>>>>> REPLACE\n\`\`\``

test.describe('made by a model', () => {
  test.setTimeout(70_000)

  test('a model begins with a ready game, and it is played out of sight before the answer ends', async ({ page, open }) => {
    await open('strata')
    const [wrong, slower] = [swap('  flyerSpeed: 999,', '  flyerSpeed: 40,'), swap('  flyerSpeed: 110,', '  flyerSpeed: 40,')]
    await ask(page, `Build a jump and run with slow bees. Use: start_game {"kind":"jump","look":"pixel","title":"Bee day"} Then say: ${swap('  lives: 3,', '  lives: 5,')}\n\n${wrong} || ${slower}\n\nRun to the flag.`)
    // it can be played while the model goes on
    await expect(panel(page).getByRole('heading', { name: 'Bee day' })).toBeVisible({ timeout: 15_000 })
    await expect(answer(page).getByRole('button', { name: 'Copy answer' })).toBeVisible({ timeout: 40_000 })
    await expect(panel(page)).toContainText('2 of 2')
    await expect.poll(() => run<string>(page, 'JSON.stringify([GAME.lives, GAME.flyerSpeed, GAME.look])').catch(() => ''), { timeout: 10_000 }).toBe('[5,40,"pixel"]')
    await expect(answer(page)).toContainText('Run to the flag.')
    await answer(page).getByRole('button', { name: /^Worked for/ }).click()
    await expect(answer(page)).toContainText('Began with a jump and run that already works')
    await expect(answer(page)).toContainText('Played the game and found a problem')
    await expect(answer(page)).toContainText('Played the game, and nothing broke')
  })

  test('a level that nobody can win goes back to the model', async ({ page, open }) => {
    await open('strata')
    const [weak, strong] = [swap('  jumpPower: 850,', '  jumpPower: 500,'), swap('  jumpPower: 500,', '  jumpPower: 900,')]
    await ask(page, `Build a jump and run. Use: start_game {"kind":"jump"} Then say: ${weak} || ${strong}`)
    await expect(answer(page).getByRole('button', { name: 'Copy answer' })).toBeVisible({ timeout: 45_000 })
    await answer(page).getByRole('button', { name: /^Worked for/ }).click()
    await answer(page).getByText('Played the game and found a problem').click()
    await expect(answer(page)).toContainText('Level 1: the hero can\'t get to the')
    await expect(answer(page).getByText('Played the game, and nothing broke')).toBeVisible()
  })

  test.describe('with a mistake', () => {
    test.use({ broken: true })

    test('a mistake in a game goes back to the model, and it can play by itself', async ({ page, open }) => {
      await open('strata')
      const [broken, right] = [swap("  music(GAME.music)", '  musik(GAME.music)'), swap('  musik(GAME.music)', '  music(GAME.music)')]
      await ask(page, `Build a jump and run. Use: start_game {"kind":"jump"} then try_game {"script":"await press('ArrowRight', 500); return look()"} Then say: ${broken} || ${right}`)
      await expect(answer(page).getByRole('button', { name: 'Copy answer' })).toBeVisible({ timeout: 45_000 })
      await answer(page).getByRole('button', { name: /^Worked for/ }).click()
      await answer(page).getByText('Played the game, and nothing broke').first().click()
      await expect(answer(page)).toContainText('"onGround":true')
      await answer(page).getByText('Played the game and found a problem').click()
      await expect(answer(page)).toContainText('musik is not defined')
      await expect.poll(() => run<number>(page, 'time()').catch(() => 0), { timeout: 10_000 }).toBeGreaterThan(0)
      await expect(panel(page)).not.toContainText('doesn’t work')
    })
  })
})

test('a picture of the person stands in the game, also for a model that can’t see', async ({ page, open }) => {
  await open('ollama')
  await pickModel(page, 'qwen3:8b')
  const cat = Buffer.from('iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8z8BQDwAEhQGAhKmMIQAAAABJRU5ErkJggg==', 'base64')
  await page.locator('input[type=file]').setInputFiles({ name: 'my cat.png', mimeType: 'image/png', buffer: cat })
  await expect(page.getByRole('img', { name: 'my cat.png' })).toBeVisible()
  const game = ready('jump').replace("hero: 'hero'", "hero: 'my cat.png'").replace("sprite('bee', { anim: 'walk' })", "sprite('🦊')")
  await ask(page, `Make a game with my cat. Write this:\n\`\`\`html\n${game}\n\`\`\``)
  await expect.poll(() => run<string>(page, "JSON.stringify(get('hero').map((h) => [h.picture, h.height]))").catch(() => ''), { timeout: 20_000 }).toBe('[["my cat.png",64]]')
  // it is drawn, and any emoji is a picture too
  expect(await run(page, "get('hero')[0].width > 0 && get('bee')[0].picture === '🦊' && getSprite('🦊').loaded")).toBe(true)
  await expect(panel(page)).not.toContainText('doesn’t work')
})
