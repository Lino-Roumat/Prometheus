import type { Page } from 'playwright/test'
import { answer, ask, expect, test } from './run'

const panel = (page: Page) => page.getByRole('complementary', { name: 'Side panel' })
const inside = (page: Page) => panel(page).frameLocator('iframe')
const dialog = (page: Page) => page.getByRole('dialog', { name: 'Make a game' })
const score = (page: Page) => inside(page).locator('.kit-bar')

/** One of the games to begin with, from the page of all creations. */
async function begin(page: Page, name: string) {
  await page.getByRole('navigation', { name: 'Main' }).getByRole('button', { name: 'Creations' }).click()
  await page.getByRole('button', { name: 'Make a game' }).click()
  await dialog(page).getByRole('button', { name }).click()
  await expect(dialog(page)).toHaveCount(0)
}
/** Holds a key until it had its effect. */
async function hold(page: Page, key: string, until: () => Promise<void>) {
  await page.keyboard.down(key)
  await until()
  await page.keyboard.up(key)
}
/** A line above the game pushes it down when it comes or goes. Before the game has its new size, a click in it can miss. */
const settled = (page: Page) => expect.poll(async () => {
  const [given, taken] = [await panel(page).locator('iframe').evaluate((f) => f.clientHeight), await inside(page).locator('body').evaluate(() => innerHeight)]
  return taken - given
}).toBe(0)
/** Moves a slider under the game, the way a hand does. */
const slide = (page: Page, name: string, to: number) => inside(page).getByRole('slider', { name }).fill(String(to))

for (const [name, title] of [['Jumping game', 'Coin Hop'], ['Seen from above', 'Lost Key'], ['Puzzle', 'Box Garden']] as const) {
  test(`a game to begin with is there at once and can be played: ${name}`, async ({ page, open }) => {
    await open('strata')
    await begin(page, name)
    await expect(answer(page)).toContainText('It works already')
    await expect(answer(page).getByRole('status').first()).toHaveText('Ready')
    await expect(answer(page).getByRole('button', { name: title })).toBeVisible()
    await expect(inside(page).getByRole('heading', { name: title })).toBeVisible()
    await inside(page).getByRole('button', { name: 'Start', exact: true }).click()
    await expect(inside(page).getByRole('heading', { name: title })).toBeHidden()
    const where = () => inside(page).locator('canvas').evaluate(() => (window as unknown as { game: { hero: { x: number } } }).game.hero.x)
    const before = await where()
    await hold(page, 'ArrowRight', async () => {
      if (name === 'Jumping game') await expect(score(page)).toContainText(/Score [1-9]/)
      else if (name === 'Puzzle') await expect(score(page)).toContainText('Level 2/3')
      else await expect.poll(where).toBeGreaterThan(before + 30)
    })
    await expect(panel(page)).not.toContainText('doesn’t work')
    await expect(panel(page)).not.toContainText('blocked here')
  })
}

test('numbers that feel right with the sliders go into the game, and the model knows them', async ({ page, open }) => {
  test.setTimeout(45_000)
  const address = await open('strata')
  await begin(page, 'Jumping game')
  await expect(inside(page).getByRole('slider')).toHaveCount(0)
  await inside(page).getByRole('button', { name: 'Show the sliders' }).click()
  await expect(inside(page).getByRole('slider')).toHaveCount(5)
  await slide(page, 'Speed 220', 300)
  await slide(page, 'Jump height', 700)
  await expect(panel(page)).toContainText('You set speed to 300, jump to 700.')
  await settled(page)
  await inside(page).getByRole('button', { name: 'As before' }).click()
  await expect(panel(page)).not.toContainText('You set')
  await slide(page, 'Speed 220', 340)
  await panel(page).getByRole('button', { name: 'Keep it in the game' }).click()
  await expect(panel(page)).toContainText('2 of 2')
  await expect(page.locator('.bubble').last()).toContainText('Keep these numbers in “Coin Hop”: speed to 340')
  await expect(panel(page)).not.toContainText('You set')
  await settled(page)
  await inside(page).getByRole('button', { name: 'Show the sliders' }).click()
  await expect(inside(page).getByRole('slider', { name: 'Speed 340' })).toBeVisible()

  // the next change builds on it
  await ask(page, 'Write this:\n```html\n<<<<<<< SEARCH\n  numbers: { speed: 340, jump: 520, gravity: 1200, enemySpeed: 60, lives: 3 },\n=======\n  numbers: { speed: 340, jump: 520, gravity: 1200, enemySpeed: 60, lives: 5 },\n>>>>>>> REPLACE\n```')
  await expect(panel(page)).toContainText('3 of 3', { timeout: 15_000 })
  await expect(score(page)).toContainText('Lives 5')

  // outside of Prometheus nobody brings the kit, so it goes along
  await panel(page).getByRole('button', { name: 'Share your game' }).click()
  await page.getByRole('dialog').getByRole('button', { name: 'Save the game' }).click()
  await expect(page.getByRole('dialog').getByRole('button', { name: 'Saved' })).toBeVisible()
  const saved = (await (await page.request.get(`${address}/api/shell/save_text`)).json()) as { args: { name: string; text: string } }[]
  const { name, text } = saved.at(-1)!.args
  expect(name).toBe('Coin Hop.html')
  expect(text).not.toContain('src="game-kit.js"')
  const alone = await page.context().newPage()
  await alone.route('**/*', (r) => r.fulfill({ body: text, contentType: 'text/html' }))
  await alone.goto('http://game.example/')
  await alone.getByRole('button', { name: 'Start', exact: true }).click()
  await hold(alone, 'ArrowRight', () => expect(alone.locator('.kit-bar')).toContainText(/Score [1-9]/))
  await expect(alone.getByRole('button', { name: 'Show the sliders' })).toHaveCount(0)
})

test('the + of a new chat begins a game too, and one with a mistake says what is wrong', async ({ page, open }) => {
  await open('strata')
  await page.getByRole('button', { name: 'Add to your message' }).click()
  await page.getByRole('button', { name: 'Make a game' }).click()
  await dialog(page).getByRole('button', { name: 'Puzzle' }).click()
  await expect(inside(page).getByRole('button', { name: 'Start', exact: true })).toBeVisible()
  await page.getByRole('button', { name: 'Add to your message' }).click()
  await expect(page.getByRole('button', { name: 'Add files' })).toBeVisible()
  await expect(page.getByRole('button', { name: 'Make a game' })).toHaveCount(0)
  await page.keyboard.press('Escape')
})

test.describe('with a mistake in it', () => {
  test.use({ broken: true })
  test('a level with a letter nobody knows says so, and can still be played', async ({ page, open }) => {
    await open('strata')
    await ask(page, 'Write this:\n```html\n<!doctype html>\n<title>Odd</title>\n<script src="game-kit.js"></script>\n<script>\nmakeGame({ title: \'Odd\', levels: [`\n.....\n.H.Q.\n#####`] })\n</script>\n```')
    await expect(panel(page)).toContainText('Level 1 has the letter "Q", and no piece has it.', { timeout: 15_000 })
    await inside(page).getByRole('button', { name: 'Start', exact: true }).click()
    await expect(score(page)).toContainText('Lives 3')
  })
})
