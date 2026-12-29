import type { Page } from 'playwright/test'
import { answer, ask, expect, test } from './run'
import { tellPc } from './phones'

async function find(page: Page, words: string) {
  await page.keyboard.press('Control+k')
  const dialog = page.getByRole('dialog', { name: 'Search your workspace' })
  await dialog.getByRole('textbox').fill(words)
  return dialog
}

test('search filters project documents by project and date and opens the stored file', async ({ page, open }) => {
  const pc = await open('ollama')
  const create = (name: string) => tellPc<{ id: string }>(pc, 'call', 'save_project', { name, instructions: '' })
  const a = await create('Night sky')
  const b = await create('Sunrise')
  const file = await tellPc<{ id: string }>(pc, 'call', 'add_file', { name: 'stars.txt', mime: 'text/plain', size: 12, text: 'Northern sky' })
  await tellPc(pc, 'call', 'add_project_file', { id: a.id, file: file.id })
  await page.reload()
  await expect(page.getByRole('navigation', { name: 'Main' })).toBeVisible()
  const dialog = await find(page, 'sky')
  const hits = dialog.locator('.results .item')
  await expect(hits).toHaveCount(2)
  await dialog.getByLabel('Content type').selectOption('document')
  await expect(hits).toHaveCount(1)
  await dialog.getByLabel('Filter by project').selectOption(b.id)
  await expect(dialog.getByText(/Nothing found/)).toBeVisible()
  await dialog.getByLabel('Filter by project').selectOption(a.id)
  await expect(hits).toContainText('Northern sky')
  await dialog.getByLabel('Filter by date').selectOption('range')
  await dialog.getByLabel('Through').fill('2001-01-01')
  await expect(dialog.getByText(/Nothing found/)).toBeVisible()
  await dialog.getByLabel('Filter by date').selectOption('any')
  await hits.click()
  await expect(page.getByRole('region', { name: 'stars.txt' })).toContainText('Northern sky')
  const again = await find(page, 'night')
  await again.getByLabel('Content type').selectOption('project')
  await again.getByRole('button', { name: /Night sky/ }).click()
  await expect(page.getByRole('heading', { name: 'Night sky', level: 1 })).toBeVisible()
})

test('open a creation directly by the words inside it', async ({ page, open }) => {
  await open('strata')
  await ask(page, 'Write this:\n~~~html\n<!DOCTYPE html><html><head><title>Seaglass</title></head><body>Azure harbour</body></html>\n~~~')
  await expect(answer(page).getByRole('button', { name: 'Copy answer' })).toBeVisible()
  await page.keyboard.press('Control+n')
  const dialog = await find(page, 'harbou')
  await dialog.getByLabel('Content type').selectOption('creation')
  await dialog.getByRole('button', { name: /Seaglass/ }).click()
  await expect(page.getByRole('complementary', { name: 'Side panel' }).frameLocator('iframe').locator('body')).toContainText('Azure harbour')
})
