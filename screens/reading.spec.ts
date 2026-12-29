// What Prometheus is doing: which words it reads, and which step of a big job it works on. "leisurely" lets the
// pretend model read for a while before each round.

import type { Page } from 'playwright/test'
import { folder, uses } from './boat'
import { answer, ask, box, expect, test } from './run'

const status = (page: Page) => answer(page).getByRole('status')
const finished = (page: Page) => expect(answer(page).getByText(/Worked for/)).toBeVisible({ timeout: 15_000 })
const side = (page: Page) => page.getByRole('navigation', { name: 'Main' })
const now = (page: Page) => page.getByRole('region', { name: 'Steps' }).locator('[aria-current=step]')
const ring = (page: Page) => now(page).locator('i')
const turns = (page: Page) => ring(page).evaluate((i) => getComputedStyle(i).animationName)

async function game(page: Page) {
  await side(page).getByRole('button', { name: 'Projects', exact: true }).click()
  await page.getByRole('button', { name: 'New project' }).first().click()
  await page.getByRole('dialog').getByLabel('Name').fill('Video game')
  await page.getByRole('dialog').getByRole('button', { name: 'Create' }).click()
}

test('it says whether it reads the message or a file too', async ({ page, open }) => {
  await open('strata')
  await ask(page, 'leisurely Write this: Hello.')
  await expect(status(page)).toHaveText('Reading your message')
  await finished(page)
  await page.locator('.composer input[type=file]').first().setInputFiles({ name: 'plan.txt', mimeType: 'text/plain', buffer: Buffer.from('Row.') })
  await expect(page.locator('.composer').getByText('plan.txt')).toBeVisible()
  await box(page).fill('leisurely Write this: Good plan.')
  await box(page).press('Enter')
  await expect(status(page)).toHaveText('Reading your message and plan.txt')
})

test('after a step it says what that brought', async ({ page, open }) => {
  await open('strata')
  await folder(page)
  await ask(page, `leisurely ${uses(['read_file', { path: 'README.md' }], ['run', { command: 'echo hi', why: 'Say hi' }])}`)
  await expect(status(page)).toHaveText('Reading README.md')
  await expect(status(page)).toHaveText('Reading the result', { timeout: 15_000 })
  await finished(page)
})

test('it says from which conversation words came along', async ({ page, open }) => {
  await open('strata')
  await game(page)
  await ask(page, 'For the game: Character A is blue and Character B is red.')
  await finished(page)
  await page.locator('.topbar-title').getByRole('button', { name: 'Video game' }).click()
  await page.getByRole('button', { name: 'New conversation', exact: true }).first().click()
  await ask(page, 'What colors are Character A and Character B? leisurely Write this: Well.')
  await expect(status(page)).toHaveText('Reading your message and the main chat')
  await expect(answer(page).getByRole('group', { name: 'Used another conversation' })).toBeVisible({ timeout: 15_000 })
})

test('the step it works on has a moving ring', async ({ page, open }) => {
  await open('strata')
  await folder(page)
  await ask(page, uses(['to_do', { steps: ['Draw the sail', 'Add the mast'] }], ['to_do', { done: [1] }], ['run', { command: 'sleep 3', why: 'Look at the wind' }]))
  await expect(now(page)).toHaveText('Add the mast', { timeout: 15_000 })
  expect(await turns(page)).toBe('to-do-turn')
  // the copy before the first change is long done
  await expect(status(page)).toHaveText('Look at the wind')
  await finished(page)
  // nothing goes on any more
  await expect(now(page)).toHaveCount(0)
})

test('the ring stands still while it waits for a yes', async ({ page, open }) => {
  await open('strata')
  await game(page)
  // without files there is nothing to make a list for
  await page.locator('aside input[type=file]').setInputFiles({ name: 'notes.txt', mimeType: 'text/plain', buffer: Buffer.from('Ask Ada.') })
  await expect(page.getByRole('complementary', { name: 'About this project' }).getByRole('listitem')).toHaveCount(1)
  await ask(page, uses(['to_do', { steps: ['Draw the sail', 'Add the mast'] }], ['start_threads', { threads: [{ name: 'Sail', job: 'Write this: Drawn.' }] }]))
  await expect(page.getByRole('button', { name: 'Start 1 thread' })).toBeVisible()
  await expect(now(page)).toHaveText('Draw the sail')
  expect(await turns(page)).toBe('none')
})

test('without animation the step still stands out', async ({ page, open }) => {
  await open('strata')
  await side(page).getByRole('button', { name: 'Settings' }).click()
  await page.getByRole('switch', { name: 'Animate Nano' }).click()
  await folder(page)
  await ask(page, uses(['to_do', { steps: ['Draw the sail', 'Add the mast'] }], ['run', { command: 'sleep 3', why: 'Look at the wind' }]))
  await expect(now(page)).toHaveText('Draw the sail', { timeout: 15_000 })
  expect(await turns(page)).toBe('none')
  const colour = (at: number) => page.getByRole('region', { name: 'Steps' }).locator('li > i').nth(at).evaluate((i) => getComputedStyle(i).borderTopColor)
  expect(await colour(0)).not.toBe(await colour(1))
  await finished(page)
})
