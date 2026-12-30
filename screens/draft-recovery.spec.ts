import { answer, ask, box, expect, test } from './run'

test('a fresh screen can recover both boxes and a private attachment without a close event', async ({ open, page }) => {
  const pc = await open('strata')
  await ask(page, 'first')
  await expect(answer(page)).toContainText('You said: first')
  const title = 'Softer water waves'
  await expect(page.locator('.topbar-title')).toHaveText(title)
  const saved = (words: string) => page.waitForResponse(r =>
    r.url().endsWith('/api/call/save_drafts') && r.ok() && r.request().postData()?.includes(words) === true)
  const chat = saved('in the chat')
  await box(page).fill('in the chat')
  await chat
  await page.keyboard.press('Control+n')
  await expect(box(page)).toHaveValue('')
  await page.locator('.composer input[type=file]').first().setInputFiles({
    name: 'unsent.txt', mimeType: 'text/plain', buffer: Buffer.from('not sent'),
  })
  await expect(page.getByText('unsent.txt', { exact: true })).toBeVisible()
  const home = saved('home text')
  await box(page).fill('home text')
  expect((await home).request().postDataJSON()).toEqual({ new: { words: 'home text', ids: [expect.any(String)] } })

  // Open before the first page unloads, so this cannot depend on a shutdown save.
  const second = await page.context().newPage()
  await second.goto(pc)
  await expect(box(second)).toHaveValue('home text')
  await expect(second.getByText('unsent.txt')).toBeVisible()
  await second.getByRole('navigation').getByRole('button', { name: title, exact: true }).click()
  await expect(box(second)).toHaveValue('in the chat')
  await expect(second.getByText('unsent.txt')).toHaveCount(0)
  await second.close()
})
