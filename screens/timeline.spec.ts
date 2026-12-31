import type { OpenChat, Step } from '../src/types'
import { answer, ask, expect, test } from './run'

// Hold one read at a precise point in the stream so these interactions don't race
// the simulated model. The real chat opens, navigates and renders the snapshot.
for (const legacy of [false, true]) {
  test(`thinking after a tool opens its whole timeline (${legacy ? 'legacy' : 'timed'} thought)`, async ({ page, open }) => {
    await open('strata')
    await ask(page, 'Timeline example')
    await expect(answer(page).locator('.under')).toBeVisible()
    await page.getByRole('button', { name: 'Settings' }).click()
    await page.route('**/api/call/chat', async route => {
      const response = await route.fetch()
      const chat: OpenChat = await response.json()
      const m = chat.messages.at(-1)!
      const earlier = 'Review the project files.'
      m.body = 'Checking the game.'
      m.thinking = earlier + 'Checking the reward.'
      m.thoughtTimes = legacy ? undefined : [[earlier.length, 2000]]
      m.state = 'running'
      const step: Step = { id: 'timeline-plan', round: 1, tool: 'plan', state: 'done', bodyAt: m.body.length, thinkingAt: earlier.length, totalMs: 200, shown: { points: [{ text: 'Deal the cards' }, { text: 'Award a win' }] } }
      m.steps = [step, { ...step, id: 'timeline-file', round: 2, tool: 'lookup', shown: { title: 'Read game files', detail: 'game.js' } }]
      chat.running = { messageId: m.id, phase: 'reading', from: [], behind: null, calling: null }
      await route.fulfill({ response, json: chat })
    })
    await page.locator('.chat-link').first().click()
    const article = answer(page)
    const header = article.getByRole('status').getByRole('button', { name: /^Thinking for / })
    const plan = article.getByRole('region', { name: 'What must work' })
    const thoughts = article.getByRole('group', { name: 'Its thoughts' })
    await expect(header).toHaveAttribute('aria-expanded', 'false')
    await expect(plan).toHaveCount(0)
    await header.press('Enter')
    const timeline = article.locator('.steps')
    const current = timeline.getByRole('button', { name: /^Thinking for / })
    await expect(timeline.getByRole('button', { name: /steps? done$/ })).toHaveCount(0)
    await expect(timeline.getByRole('button', { name: legacy ? 'Thoughts' : 'Thought for 2 s', exact: true })).toBeVisible()
    await expect(timeline.getByRole('region', { name: 'What must work' })).toHaveCount(1)
    await expect(plan).toContainText('What must work · 2 points')
    await expect(plan.getByRole('listitem')).toHaveCount(2)
    await expect(article.locator(':scope > .plan-card')).toHaveCount(0)
    await expect(timeline).toHaveText(/Checking the game\.[\s\S]*What must work[\s\S]*Read game files[\s\S]*Thinking for/)
    await expect(current).toHaveAttribute('aria-expanded', 'false')
    await expect(thoughts).toHaveCount(0)
    if (process.env.SHOTS && !legacy) {
      for (const colorScheme of ['light', 'dark'] as const) {
        await page.emulateMedia({ colorScheme })
        await page.screenshot({ path: `${process.env.SHOTS}/timeline-${colorScheme}.png` })
      }
      await page.setViewportSize({ width: 390, height: 844 })
      await page.screenshot({ path: `${process.env.SHOTS}/timeline-narrow.png` })
    }
    await current.press('Space')
    await expect(thoughts).toHaveText('Checking the reward.')
    await expect(article.getByText('Checking the reward.', { exact: true })).toHaveCount(1)
    await header.press('Space')
    await expect(timeline).toHaveCount(0)
    await header.press('Enter')
    await expect(current).toHaveAttribute('aria-expanded', 'false')
    await expect(plan.getByRole('button', { name: 'Change' })).toBeVisible()
  })
}
