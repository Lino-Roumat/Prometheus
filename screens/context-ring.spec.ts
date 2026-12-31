import type { OpenChat } from '../src/types'
import { ask, pickModel } from './run'
import { expect, say, test } from './phones'

test('the composer shows the saved context for this chat and model only', async ({ open, page }) => {
  await open('ollama')
  const ring = page.getByRole('button', { name: 'Context used', exact: true })
  const tip = page.locator('.context-tip')
  await expect(ring).toHaveCount(0)
  await pickModel(page, 'gemma3')
  // Pin known saved measurements at the read boundary; all navigation and inputs use the real app.
  await page.route('**/api/call/chat', async route => {
    const response = await route.fetch()
    const chat: OpenChat = await response.json()
    for (const m of chat.messages) if (m.role === 'assistant' && m.usage) {
      m.usage = { ...m.usage, context: chat.messages[0]?.body === 'First context' && chat.messages.length <= 2 ? 12400 : 28000, limit: 32768, inputGuessed: false, outputGuessed: false }
    }
    await route.fulfill({ response, json: chat })
  })
  await ask(page, 'First context')
  await ring.hover()
  await expect(tip).toHaveText('Context used: 12,400 of 32,768 (38%)')
  await page.mouse.move(0, 0)
  await expect(tip).toHaveCount(0)
  await page.getByRole('button', { name: 'Choose a model' }).focus()
  await page.keyboard.press('Shift+Tab')
  await expect(ring).toBeFocused()
  await expect(tip).toBeVisible()
  await page.keyboard.press('Escape')
  await expect(tip).toHaveCount(0)
  await page.getByRole('button', { name: 'New chat', exact: true }).click()
  await expect(ring).toHaveCount(0)
  await ask(page, 'Second context')
  await ring.hover()
  await expect(tip).toContainText('Context used: 28,000 of 32,768 (85%)')
  await expect(tip).toContainText('Nearly full. Answers may get worse. A new chat helps.')
  await expect(ring).toHaveAttribute('data-full', 'true')
  await expect(page.locator('.chat-link')).toHaveCount(2)
  await page.locator('.chat-link').last().click()
  await expect(page.locator('.bubble')).toHaveText('First context')
  await ring.hover()
  await expect(tip).toHaveText('Context used: 12,400 of 32,768 (38%)')
  // Leave the pointer there: a longer warning must not grow down over its trigger.
  await ask(page, 'Use more context')
  await expect(ring).toHaveAttribute('data-full', 'true')
  await ring.hover()
  await expect(tip).toContainText('Nearly full.')
  await pickModel(page, 'qwen3:8b')
  await expect(ring).toHaveCount(0)
})

test('tapping context on the phone opens the reading without expanding the composer', async ({ add }) => {
  const { phone } = await add('ollama')
  const ring = phone.getByRole('button', { name: 'Context used', exact: true })
  await expect(ring).toHaveCount(0)
  await say(phone, 'Show context on phone')
  await expect(ring).toBeVisible()
  const composer = phone.locator('.composer')
  const height = await composer.evaluate(el => el.getBoundingClientRect().height)
  await ring.tap()
  await expect(phone.getByRole('tooltip')).toContainText(/Context used: .* of [\d,]+ \(\d+%\)/)
  expect(await composer.evaluate(el => el.getBoundingClientRect().height)).toBe(height)
  await phone.getByRole('textbox', { name: 'Your message' }).tap()
  await expect(phone.getByRole('tooltip')).toHaveCount(0)
})
