// A game as one file: what is saved is opened by itself, without Prometheus and without internet.
import { writeFileSync } from 'node:fs'
import type { Page } from 'playwright/test'
import { PAGES } from './made'
import { answer, ask, expect, test } from './run'

const panel = (page: Page) => page.getByRole('complementary', { name: 'Side panel' })
const inside = (page: Page) => panel(page).frameLocator('iframe')
const share = (page: Page) => page.getByRole('dialog', { name: 'Share your game' })

/** Presses the button, and gives what would have been written to the PC. */
async function saved(page: Page): Promise<{ name: string; text: string }> {
  const asked = page.waitForRequest('**/save_text')
  await share(page).getByRole('button', { name: 'Save the game' }).click()
  await expect(share(page).getByRole('button', { name: 'Saved' })).toBeVisible()
  return (await asked).postDataJSON()
}

test('a game that is shared runs from its one file, with everything in it', async ({ page, open, browser }, info) => {
  await open('')
  await page.getByRole('navigation', { name: 'Main' }).getByRole('button', { name: 'Creations' }).click()
  await page.getByRole('button', { name: 'Make a game' }).click()
  await page.getByRole('dialog', { name: 'Make a game' }).getByRole('button', { name: 'Jumping game' }).click()
  await expect(inside(page).getByRole('button', { name: 'Start', exact: true })).toBeVisible()
  await panel(page).getByRole('button', { name: 'Share your game' }).click()
  await expect(share(page)).toContainText(' MB')
  await expect(share(page)).toContainText('No outside files detected')
  await expect(share(page)).not.toContainText('keyboard')
  if (process.env.SHOTS) await page.screenshot({ path: `${process.env.SHOTS}/share.png` })
  const { name, text } = await saved(page)
  expect(name).toBe('Coin Hop.html')

  const file = info.outputPath(name)
  writeFileSync(file, text)
  const elsewhere = await browser.newContext({ offline: true })
  const alone = await elsewhere.newPage()
  const wrong: string[] = []
  alone.on('pageerror', (e) => wrong.push(e.message))
  alone.on('requestfailed', (r) => wrong.push(r.url()))
  await alone.goto(`file://${file}`)
  await expect(alone).toHaveTitle('Coin Hop')
  // the sliders are only for whoever makes the game
  await expect(alone.getByRole('button', { name: 'Start', exact: true })).toBeVisible()
  await expect(alone.getByRole('button', { name: 'Show the sliders' })).toHaveCount(0)
  await alone.getByRole('button', { name: 'Start', exact: true }).click()
  const x = () => alone.evaluate(() => (window as unknown as { game: { hero: { x: number } } }).game.hero.x)
  const before = await x()
  await alone.keyboard.down('ArrowRight')
  await expect.poll(x).toBeGreaterThan(before + 20)
  await alone.keyboard.up('ArrowRight')
  expect(await alone.evaluate(() => [document.compatMode, document.characterSet, document.querySelector('link[rel=icon]')?.getAttribute('href')?.slice(0, 15)])).toEqual(['CSS1Compat', 'UTF-8', 'data:image/png;'])
  if (process.env.SHOTS) await alone.screenshot({ path: `${process.env.SHOTS}/share-alone.png` })
  expect(wrong).toEqual([])
  await elsewhere.close()

  const phone = await browser.newContext({ offline: true, hasTouch: true, viewport: { width: 390, height: 844 } })
  const mobile = await phone.newPage()
  mobile.on('pageerror', (e) => wrong.push(e.message))
  mobile.on('requestfailed', (r) => wrong.push(r.url()))
  await mobile.goto(`file://${file}`)
  await mobile.getByRole('button', { name: 'Start', exact: true }).tap()
  const right = mobile.getByRole('button', { name: 'right', exact: true })
  await expect(right).toBeVisible()
  const box = (await right.boundingBox())!
  const finger = await phone.newCDPSession(mobile)
  const position = () => mobile.evaluate(() => (window as unknown as { game: { hero: { x: number } } }).game.hero.x)
  const initial = await position()
  await finger.send('Input.dispatchTouchEvent', { type: 'touchStart', touchPoints: [{ x: box.x + box.width / 2, y: box.y + box.height / 2 }] })
  await expect.poll(position).toBeGreaterThan(initial + 20)
  await finger.send('Input.dispatchTouchEvent', { type: 'touchEnd', touchPoints: [] })
  expect(wrong).toEqual([])
  await phone.close()
})

test('a game with a library from the internet has it inside, and hears what it misses', async ({ page, open, browser }, info) => {
  await open('strata')
  const game = PAGES.threeNew!.replace('<title>Test', '<title>Cave').replace('</body>', `<canvas id="more"></canvas><img src="https://pics.example/hero.png"><script>addEventListener('keydown', () => {})</script></body>`)
  await ask(page, `Write this:\n${game}`)
  await expect(answer(page).getByRole('button', { name: 'Copy answer' })).toBeAttached({ timeout: 15_000 })
  await panel(page).getByRole('button', { name: 'Share your game' }).click()
  await expect(share(page)).toContainText('It still needs the internet, for pics.example.')
  await expect(share(page)).toContainText('only listens to a keyboard')
  const { text } = await saved(page)
  if (process.env.SHOTS) await page.screenshot({ path: `${process.env.SHOTS}/share-keys.png` })
  const file = info.outputPath('cave.html')
  writeFileSync(file, text)
  const elsewhere = await browser.newContext({ offline: true })
  const alone = await elsewhere.newPage()
  await alone.goto(`file://${file}`)
  await expect(alone.locator('#out')).toHaveText('works')
  await elsewhere.close()

  // it says nothing about which keys it means, so a model is asked
  await share(page).getByRole('button', { name: 'Add touch buttons' }).click()
  await expect(share(page)).toHaveCount(0)
  await expect(page.locator('.bubble').last()).toContainText('Add buttons on the screen for every key this game uses')
})

test('a missing file alone rules out the clean sharing message', async ({ page, open }) => {
  await open('strata')
  const game = PAGES.threeNew!.replace('</body>', '<canvas></canvas><img src="hero.png"><script>addEventListener("keydown", () => {})</script></body>')
  await ask(page, `Write this:\n${game}`)
  await expect(answer(page).getByRole('button', { name: 'Copy answer' })).toBeAttached({ timeout: 15_000 })
  await panel(page).getByRole('button', { name: 'Share your game' }).click()
  await expect(share(page)).toContainText('hero.png')
  await expect(share(page)).not.toContainText('No outside files detected')
  expect((await saved(page)).text).toContain('hero.png')
})
