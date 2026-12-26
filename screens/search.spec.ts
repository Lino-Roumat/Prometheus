import type { Page } from 'playwright/test'
import { answer, ask, box, expect, test } from './run'

async function find(page: Page, words: string) {
  await page.keyboard.press('Control+k')
  const field = page.getByRole('textbox', { name: 'Search your chats' })
  await field.fill(words)
  return field
}

test('a result in another version can be read without moving the draft or changing the next reply', async ({ page, open }) => {
  await open('ollama')
  await ask(page, 'opening')
  await expect(answer(page)).toContainText('You said: opening')
  await ask(page, 'marsneedle')
  await expect(answer(page)).toContainText('You said: marsneedle')
  await page.getByText('marsneedle', { exact: true }).hover()
  await page.getByRole('button', { name: 'Edit question' }).last().click()
  const edit = page.getByRole('textbox', { name: 'Edit question' })
  await edit.fill('lunar')
  await edit.press('Enter')
  await expect(answer(page)).toContainText('You said: lunar')
  await box(page).fill('unsent message')
  await page.keyboard.press('Control+n')
  await find(page, 'marsneedle')
  await page.getByRole('dialog').getByRole('button', { name: /marsneedle/ }).click()
  const preview = page.getByRole('dialog', { name: 'Another version of this chat' })
  await expect(preview.locator('mark')).toHaveText('marsneedle')
  await expect(preview).toContainText('You said: marsneedle')
  await expect(preview).not.toContainText('lunar')
  await preview.getByRole('button', { name: 'Back to current version' }).click()
  await expect(answer(page)).toContainText('You said: lunar')
  await expect(box(page)).toHaveValue('unsent message')

  await (await find(page, 'marsnee')).press('Enter')
  await preview.getByRole('button', { name: 'Continue here' }).click()
  await expect(answer(page)).toContainText('You said: marsneedle')
  await expect(page.locator('.search-hit mark')).toBeInViewport()
  await expect(box(page)).toHaveValue('unsent message')
})

test('Enter waits for the current search even when the previous results were visible', async ({ page, open }) => {
  await open('ollama')
  await ask(page, 'peach')
  await expect(answer(page)).toContainText('You said: peach')
  await page.keyboard.press('Control+n')
  await ask(page, 'melon')
  await expect(answer(page)).toContainText('You said: melon')
  await page.keyboard.press('Control+n')
  const field = await find(page, 'peach')
  await expect(page.getByRole('dialog').getByRole('button', { name: /peach/ })).toBeVisible()
  await field.fill('melon')
  await field.press('Enter')
  await expect(answer(page)).toContainText('You said: melon')
})

test('new input cancels a submitted search and its late response', async ({ page, open }) => {
  await open('ollama')
  await ask(page, 'peach')
  await expect(answer(page)).toContainText('You said: peach')
  await page.keyboard.press('Control+n')
  const path = '**/api/call/search'
  let release!: () => void
  const delayed = new Promise<void>((ok) => { release = ok })
  await page.route(path, async (route) => {
    const response = await route.fetch()
    if (route.request().postDataJSON().text === 'peach') await delayed
    await route.fulfill({ response })
  })
  const requested = page.waitForRequest(path)
  const field = await find(page, 'peach')
  await field.press('Enter')
  await requested
  await field.fill('unmatched')
  const none = page.getByText(/Nothing found/)
  await expect(none).toBeVisible()
  const finished = page.waitForEvent('requestfinished', (req) => req.url().endsWith('/call/search'))
  release()
  await finished
  await expect(none).toBeVisible()
  await expect(field).toHaveValue('unmatched')
})

test('an archived message opens in place and shows the matching excerpt', async ({ page, open }) => {
  await open('ollama')
  await ask(page, 'opening')
  await expect(answer(page)).toContainText('You said: opening')
  await ask(page, 'The café on the corner')
  await expect(answer(page)).toContainText('You said: The café')
  await ask(page, 'last')
  await expect(answer(page)).toContainText('You said: last')
  const row = page.locator('.chat-row').first()
  await row.hover()
  await row.getByRole('button', { name: /^Options for/ }).click()
  await page.getByRole('button', { name: 'Archive', exact: true }).click()
  await page.keyboard.press('Control+n')
  await (await find(page, 'cafe cor')).press('Enter')
  await expect(page.locator('.search-hit mark')).toHaveText(['café', 'corner'])
  await expect(page.locator('.search-hit')).toBeInViewport()
  await expect(answer(page)).toContainText('You said: last')
})

test('after a failed search, Enter retries the same words', async ({ page, open }) => {
  await open('ollama')
  await ask(page, 'apricot')
  await expect(answer(page)).toContainText('You said: apricot')
  await page.keyboard.press('Control+n')
  await page.route('**/api/call/search', (route) => route.fulfill({ status: 500, json: { code: 'storage' } }), { times: 1 })
  const field = await find(page, 'apricot')
  await expect(page.getByRole('dialog').getByRole('alert')).toBeVisible()
  await field.press('Enter')
  await expect(answer(page)).toContainText('You said: apricot')
})
