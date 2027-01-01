import type { OpenChat, Start, Step } from '../src/types'
import { answer, ask } from './run'
import { expect, say, test } from './phones'

// Hold one read at a precise point in the stream so these interactions don't race
// the simulated model. The real chat opens, navigates and renders the snapshot.
for (const stage of ['timed', 'legacy', 'quiet', 'concurrent'] as const) {
  test(`the thinking header opens the right activity for a ${stage} history`, async ({ page, open }) => {
    if (process.env.SHOTS) test.slow()
    const address = await open('strata')
    await ask(page, 'Timeline example')
    await expect(answer(page).locator('.under')).toBeVisible()
    await page.getByRole('button', { name: 'Settings' }).click()
    const start: Start = await (await page.request.post(`${address}/api/call/start`, { data: {} })).json()
    const chat: OpenChat = await (await page.request.post(`${address}/api/call/chat`, { data: { id: start.chats[0]!.id } })).json()
    const m = chat.messages.at(-1)!
    const earlier = 'Review the project files.'
    m.body = 'Checking the game.'
    m.thinking = earlier + 'Checking the reward.'
    m.thoughtTimes = stage === 'legacy' ? undefined : [[earlier.length, 2000]]
    m.state = 'running'
    const step: Step = { id: 'timeline-plan', round: 1, tool: 'plan', state: 'done', bodyAt: m.body.length, thinkingAt: earlier.length, totalMs: 200, shown: { points: [{ text: 'Deal the cards' }, { text: 'Award a win' }] } }
    m.steps = [step, { ...step, id: 'timeline-file', round: 2, tool: 'lookup', shown: { title: 'Read game files', detail: 'game.js' } }]
    if (stage === 'concurrent') m.steps.push({ ...step, id: 'ongoing', round: 3, tool: 'max', state: 'running', shown: { n: 3, of: 8 } })
    if (stage === 'quiet') {
      m.body = ''
      m.thinking = 'Waiting for the first visible step.'
      m.thoughtTimes = []
      m.steps = [
        { ...step, tool: 'to_do', shown: { began: false }, bodyAt: 0, thinkingAt: 0 },
        { ...step, id: 'queued', state: 'waiting', bodyAt: 0, thinkingAt: 0 },
      ]
    }
    chat.running = { messageId: m.id, phase: 'reading', from: [], behind: null, calling: null }
    await page.route('**/api/call/chat', route => route.fulfill({ json: chat }))
    await page.locator('.chat-link').first().click()
    const article = answer(page)
    const header = article.getByRole('status').getByRole('button', { name: /^Thinking for / })
    const plan = article.getByRole('region', { name: 'What must work' })
    const thoughts = article.getByRole('group', { name: 'Its thoughts' })
    await expect(header).toHaveAttribute('aria-expanded', 'false')
    await expect(plan).toHaveCount(0)
    const parallel = article.getByText('Trying again, attempt 3 of 8', { exact: true })
    if (stage === 'concurrent') await expect(parallel).toBeVisible()
    await header.press('Enter')
    const timeline = article.locator('.steps')
    if (stage === 'quiet') {
      // A hidden tick or a queued step is not a timeline for the person.
      await expect(thoughts).toHaveText('Waiting for the first visible step.')
      await expect(timeline.getByRole('button')).toHaveCount(0)
      return
    }
    const current = timeline.getByRole('button', { name: /^Thinking for / })
    await expect(timeline.getByRole('button', { name: /steps? done$/ })).toHaveCount(0)
    await expect(timeline.getByRole('button', { name: stage === 'legacy' ? 'Thoughts' : 'Thought for 2 s', exact: true })).toBeVisible()
    await expect(timeline.getByRole('region', { name: 'What must work' })).toHaveCount(1)
    await expect(plan).toContainText('What must work · 2 points')
    await expect(plan.getByRole('heading', { name: 'What must work', exact: true })).toHaveCount(0)
    await expect(plan.getByRole('button', { name: 'Change', exact: true })).toHaveCount(0)
    await expect(plan.getByRole('listitem')).toHaveCount(2)
    await expect(article.locator(':scope > .plan-card')).toHaveCount(0)
    await expect(timeline).toHaveText(/Checking the game\.[\s\S]*What must work[\s\S]*Read game files[\s\S]*Thinking for/)
    await expect(current).toHaveAttribute('aria-expanded', 'false')
    await expect(thoughts).toHaveCount(0)
    // Sample both labels in one browser turn, even if they just crossed a second.
    const sameClock = () => header.evaluate(el => el.textContent === document.getElementById(el.getAttribute('aria-controls')!)?.querySelector('button.step[data-now="true"]')?.textContent)
    expect(await sameClock()).toBe(true)
    if (process.env.SHOTS && stage === 'timed') {
      for (const colorScheme of ['light', 'dark'] as const) {
        await page.emulateMedia({ colorScheme })
        await page.screenshot({ path: `${process.env.SHOTS}/timeline-${colorScheme}.png` })
      }
      // The desktop window cannot be narrower than 860 px; the separate test uses the phone UI.
      await page.setViewportSize({ width: 860, height: 680 })
      await header.scrollIntoViewIfNeeded()
      await page.screenshot({ path: `${process.env.SHOTS}/timeline-narrow.png` })
    }
    expect(await sameClock()).toBe(true)
    await current.press('Space')
    await expect(thoughts).toHaveText('Checking the reward.')
    await expect(article.getByText('Checking the reward.', { exact: true })).toHaveCount(1)
    await header.press('Space')
    if (stage === 'concurrent') {
      await expect(parallel).toBeVisible()
      await expect(plan).toHaveCount(0)
      await expect(thoughts).toHaveCount(0)
    } else await expect(timeline).toHaveCount(0)
    await header.press('Enter')
    await expect(current).toHaveAttribute('aria-expanded', 'false')
    await expect(plan.locator('.plan-card')).toBeVisible()
    await expect(plan.getByRole('listitem')).toHaveCount(2)
    await expect(plan.getByRole('button', { name: 'Change', exact: true })).toHaveCount(0)
  })
}

test('on a phone the next thinking header opens work, not the current thought', async ({ add }) => {
  test.slow()
  const { phone } = await add('strata,tool')
  await say(phone, 'think hard slowly. Use: look_up {"word":"slow"}')
  const article = answer(phone)
  const header = article.getByRole('status').getByRole('button')
  await expect(header).toHaveText('slow')
  await expect(header).toHaveAttribute('aria-expanded', 'false')
  const timeline = article.locator('.steps')
  await header.tap()
  await expect(timeline.getByText('Let me look.')).toBeVisible()
  await expect(timeline.getByRole('button', { name: /steps? done$/ })).toHaveCount(0)
  await header.tap()
  await expect(header).toHaveAttribute('aria-expanded', 'false')
  await expect(header).toHaveText(/^Thinking for /, { timeout: 15_000 })
  await expect(header).toHaveAttribute('aria-expanded', 'false')
  await header.tap()
  await expect(timeline.getByText('Let me look.')).toBeVisible()
  await expect(article.getByRole('group', { name: 'Its thoughts' })).toHaveCount(0)
  await timeline.getByRole('button', { name: /^Thinking for / }).tap()
  await expect(timeline.getByRole('group', { name: 'Its thoughts' })).toContainText('Thought 1.')
  if (process.env.SHOTS) await phone.screenshot({ path: `${process.env.SHOTS}/timeline-phone.png` })
  await expect(header).toHaveText(/Worked for/)
  await expect(timeline).toHaveCount(0)
})
