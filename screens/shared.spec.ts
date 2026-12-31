import type { Page } from 'playwright/test'
import { answer, ask, box, expect, test } from './run'

const side = (page: Page) => page.getByRole('navigation', { name: 'Main' })

test('nothing of another conversation comes along by itself, and looking there can be turned off', async ({ page, open }) => {
  await open('strata')
  await side(page).getByRole('button', { name: 'Projects', exact: true }).click()
  await page.getByRole('button', { name: 'New project' }).first().click()
  await page.getByRole('dialog').getByLabel('Name').fill('Video game')
  await page.getByRole('dialog').getByRole('button', { name: 'Create' }).click()
  await ask(page, 'Character A is blue and Character B is red.')
  await expect(answer(page)).toContainText('blue')
  await expect(page.locator('.topbar-title')).toHaveText('Video gameSofter water waves')

  await page.locator('.topbar-title').getByRole('button', { name: 'Video game' }).click()
  await ask(page, 'What colors do Character A and Character B have? Write this: Here they are.')
  await expect(answer(page)).toContainText('Here they are.')
  await expect(answer(page)).not.toContainText('another conversation')

  await side(page).getByRole('button', { name: 'Settings', exact: true }).click()
  const look = page.getByRole('switch', { name: 'Look in other conversations' })
  await expect(look).toBeChecked()
  await look.click()
  await expect(look).not.toBeChecked()
  await expect(page.getByText('Off. Prometheus can’t look in the other conversations of a project.')).toBeVisible()
  await expect(box(page)).toHaveCount(0)
})
