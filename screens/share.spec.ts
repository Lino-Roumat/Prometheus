// A game leaves Prometheus as one file. Here it is opened the way a friend would do it: from the disk, without the app.
import { writeFileSync } from 'node:fs'
import type { Page } from 'playwright/test'
import { answer, ask, expect, test } from './run'

const panel = (page: Page) => page.getByRole('complementary', { name: 'Side panel' })

/** Saves it, and plays the file in a window of its own. */
async function opens(page: Page, address: string, name: RegExp, where: string) {
  await page.getByRole('button', { name: 'Save the file' }).click()
  await expect(page.getByRole('button', { name: 'Saved', exact: true })).toBeVisible()
  const log = (await (await page.request.get(`${address}/api/shell/any`)).json()) as { name: string; args: { name: string; text: string } }[]
  const saved = log.findLast((s) => s.name === 'save_text')!.args
  expect(saved.name).toMatch(name)
  writeFileSync(where, saved.text)
  const friend = await page.context().newPage()
  const wrong: string[] = []
  friend.on('pageerror', (e) => wrong.push(e.message))
  friend.on('request', (r) => /^https?:/.test(r.url()) && wrong.push(r.url()))
  await friend.goto(`file://${where}`)
  const run = <T,>(code: string) => friend.evaluate((c) => (0, eval)(c) as T, code)
  await expect.poll(() => run<number>("typeof get === 'function' ? get('hero').length : 0"), { timeout: 10_000 }).toBe(1)
  // it hears the keys, has its pictures, and reaches nothing outside
  const x = await run<number>("get('hero')[0].pos.x")
  await friend.keyboard.down('ArrowRight')
  await expect.poll(() => run<number>("get('hero')[0].pos.x")).toBeGreaterThan(x + 60)
  await friend.keyboard.up('ArrowRight')
  expect(await run<boolean>("getSprite('hero')?.loaded === true")).toBe(true)
  expect(await friend.evaluate(() => fetch('https://example.com').then(() => 'open', () => 'closed'))).toBe('closed')
  expect(wrong).toEqual([])
  return friend
}

test('a game of a chat goes to friends as one file', async ({ page, open }, info) => {
  const address = await open('strata')
  await ask(page, 'Build a jump and run. Use: start_game {"kind":"jump","title":"Bee day"} Then say: Run to the flag.')
  await expect(answer(page).getByRole('button', { name: 'Copy answer' })).toBeVisible({ timeout: 20_000 })
  await panel(page).getByRole('button', { name: 'Share' }).click()
  await expect(page.getByRole('region', { name: 'Share' })).toContainText('itch.io')
  const friend = await opens(page, address, /^Bee day\.html$/, info.outputPath('friend.html'))
  expect(await friend.title()).toBe('Bee day')
})

test('a game of a project folder goes to friends as one file', async ({ page, open }, info) => {
  const address = await open('strata')
  await page.getByRole('navigation').getByRole('button', { name: 'Projects' }).click()
  await page.getByRole('button', { name: 'New project' }).first().click()
  await page.getByRole('textbox', { name: 'Name' }).fill('Boat')
  await page.getByRole('button', { name: 'Create' }).click()
  await page.getByRole('button', { name: 'Choose a folder' }).click()
  await expect(page.locator('.folder-path')).toContainText('Boat')
  await ask(page, 'Build a jump and run. Use: start_game {"kind":"jump"} then show_app {"name":"Bee: day","page":"index.html"}')
  await answer(page).getByRole('button', { name: 'Share Bee: day' }).click({ timeout: 30_000 })
  await opens(page, address, /^Bee day\.html$/, info.outputPath('friend.html'))
})
