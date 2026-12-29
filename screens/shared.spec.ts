import type { Page } from 'playwright/test'
import { answer, ask, box, expect, test, unfold } from './run'

const side = (page: Page) => page.getByRole('navigation', { name: 'Main' })
const from = (page: Page) => answer(page).getByRole('group', { name: 'Used another conversation' })

test('an answer in a project shows which other conversations it knew of, and leads there', async ({ page, open }) => {
  await open('strata')
  await side(page).getByRole('button', { name: 'Projects', exact: true }).click()
  await page.getByRole('button', { name: 'New project' }).first().click()
  await page.getByRole('dialog').getByLabel('Name').fill('Video game')
  await page.getByRole('dialog').getByRole('button', { name: 'Create' }).click()
  await ask(page, 'Character A is blue and Character B is red.')
  await expect(answer(page)).toContainText('blue')
  await expect(from(page)).toHaveCount(0)

  await page.locator('.topbar-title').getByRole('button', { name: 'Video game' }).click()
  await page.getByRole('button', { name: 'New conversation', exact: true }).first().click()
  await expect(page.getByText('What fits your question in the other conversations comes along too.')).toBeVisible()
  await ask(page, 'What colors do Character A and Character B have? Write this: Here they are.')
  await expect(answer(page)).toContainText('Here they are.')
  await expect(from(page)).not.toContainText('Character A')
  await expect(await unfold(from(page))).toContainText('You wrote in the main chat')
  await expect(from(page)).toContainText('Character A is blue')
  await from(page).getByRole('button', { name: /^Open: You wrote/ }).click()
  await expect(page.locator('.topbar-title')).toHaveText('Video gameMain chat')
  await expect(page.locator('.search-hit')).toContainText('Character A is blue')

  // and it can be turned off
  await side(page).getByRole('button', { name: 'Settings', exact: true }).click()
  const look = page.getByRole('switch', { name: 'Look in other conversations' })
  await expect(look).toBeChecked()
  await look.click()
  await expect(look).not.toBeChecked()
  await expect(page.getByText('Off. Project conversations are not searched for context.')).toBeVisible()
  await expect(box(page)).toHaveCount(0)
})
