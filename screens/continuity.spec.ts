import { dialog } from './boat'
import { answer, ask, box, expect, pickModel, test } from './run'

test('replacing a restored setup draft retires it across restarts', async ({ open, page }) => {
  await open('strata,github')
  const old = 'Audit https://github.com/lino/boat'
  await ask(page, old)
  await expect(dialog(page)).toBeVisible()
  await page.reload()
  await expect(box(page)).toHaveValue(old)
  await box(page).fill('')
  await ask(page, 'what is a comet?')
  await expect(answer(page)).toContainText('comet')
  await page.reload()
  await page.getByRole('navigation').getByRole('button', { name: 'New chat', exact: true }).click()
  await expect(box(page)).toHaveValue('')
})

test('a later search never adds sources to an earlier answer or its copy', async ({ open, page }) => {
  await open('ollama')
  await pickModel(page, 'qwen3:8b')
  await ask(page, 'Item [1] is a chair.')
  await expect(answer(page)).toContainText('chair')
  const original = page.getByRole('article').filter({ hasText: 'You said: Item' }).first()
  await ask(page, 'Use: web_search {"query":"ocean tides"}')
  await expect(answer(page).getByRole('region', { name: 'Sources' })).toBeVisible()
  await expect(original).toContainText('Item [1] is a chair.')
  await expect(original.locator('.sources, a.cite')).toHaveCount(0)
  await original.getByRole('button', { name: 'Copy answer' }).click()
  expect(await page.evaluate(() => navigator.clipboard.readText())).not.toContain('ocean')
})

for (const stage of ['new', 'existing', 'failed']) {
  test('typing during a pending send (' + stage + ')', async ({ open, page }) => {
    await open('ollama')
    if (stage !== 'new') {
      await ask(page, 'first message')
      await expect(answer(page)).toContainText('You said: first message')
    }
    let release!: () => void
    const gate = new Promise<void>(ok => { release = ok })
    await page.route('**/api/call/ask', async r => {
      await gate
      if (stage === 'failed') await r.fulfill({ status: 503, json: { code: 'unexpected' } })
      else await r.continue()
    }, { times: 1 })
    const pending = page.waitForRequest('**/api/call/ask')
    const reply = page.waitForResponse('**/api/call/ask')
    await ask(page, 'second message')
    await pending
    await box(page).fill('words for my next question')
    release()
    await reply
    if (stage !== 'failed') await expect(answer(page)).toContainText('You said: second message')
    // looked at first, so a Send that stays grey can't be for want of words
    await expect(box(page)).toHaveValue('words for my next question')
    if (stage === 'failed') await expect(page.getByRole('button', { name: 'Send', exact: true })).toBeEnabled()
  })
}

test('what is typed behind a message that is being sent is all that stays', async ({ open, page }) => {
  await open('ollama')
  await ask(page, 'first message')
  await expect(answer(page)).toContainText('You said: first message')
  let release!: () => void
  const gate = new Promise<void>(ok => { release = ok })
  await page.route('**/api/call/ask', async r => {
    await gate
    await r.continue()
  }, { times: 1 })
  const pending = page.waitForRequest('**/api/call/ask')
  await ask(page, 'second message')
  await pending
  await page.keyboard.type(' and one more')
  await expect(box(page)).toHaveValue('second message and one more')
  release()
  await expect(answer(page)).toContainText('You said: second message')
  await expect(answer(page)).not.toContainText('one more')
  await expect(box(page)).toHaveValue('and one more')
})
