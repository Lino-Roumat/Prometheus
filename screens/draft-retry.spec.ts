import { box, expect, test } from './run'

test('after a failed save the desktop retries without another edit and clears the recovered text', async ({ open, page }) => {
  await open('ollama')
  const path = '**/api/call/save_drafts'
  await page.route(path, route => route.fulfill({ status: 503, json: { code: 'storage' } }), { times: 1 })
  const retry = page.waitForResponse(r => r.url().endsWith('/api/call/save_drafts') && r.ok())
  const text = '  résumé\nsecond line  '
  await box(page).fill(text)
  await expect(page.getByText(/could not save your latest draft/)).toBeVisible()
  expect((await retry).request().postDataJSON()).toEqual({ new: { words: text } })
  await page.reload()
  await expect(box(page)).toHaveValue(text)
  const erased = page.waitForResponse(path)
  await box(page).fill('')
  expect((await erased).ok()).toBe(true)
  await page.reload()
  await expect(box(page)).toHaveValue('')
})
