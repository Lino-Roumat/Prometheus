import type { OpenChat, Start, Step } from '../src/types'
import { answer, ask, expect, test } from './run'

const POINTS = ['Deal the cards', 'Show the enemy health', 'Keep the gold', 'Open the shop', 'Play every card', 'Award a win', 'Start a new game']
const expectedPoints = POINTS.map(words => `${words} (not tried yet)`)
const plan: Step = { id: 'one-plan', tool: 'plan', round: 1, state: 'done', bodyAt: 0, thinkingAt: 0, totalMs: 200, shown: { points: POINTS.map(text => ({ text })) } }
const read: Step = { ...plan, id: 'one-read', tool: 'lookup', round: 2, shown: { title: 'Read game files', detail: 'game.js' } }
const search: Step = { ...plan, id: 'one-search', tool: 'web_search', round: 3, state: 'running', totalMs: null, shown: { what: 'blue sails', sources: [] } }
const noCount = /steps? done$/

// Freeze the real screen at an exact status. It opens the chat through its
// normal entry point; the clock and browser interactions stay live.
for (const stage of ['reading', 'searching', 'quiet search', 'finished'] as const) {
  test(`one status opens the entire plan and activity while ${stage}`, async ({ page, open }) => {
    if (process.env.SHOTS) test.slow()
    const address = await open('strata')
    await ask(page, 'Check this game')
    await expect(answer(page).locator('.under')).toBeVisible()
    await page.getByRole('button', { name: 'Settings' }).click()
    const expand = page.getByRole('switch', { name: 'Show work while answering' })
    if (stage === 'quiet search') {
      await expand.click()
      await expect(expand).toHaveAttribute('aria-checked', 'false')
    } else await expect(expand).toHaveAttribute('aria-checked', 'true')
    const start: Start = await (await page.request.post(`${address}/api/call/start`, { data: {} })).json()
    const chat: OpenChat = await (await page.request.post(`${address}/api/call/chat`, { data: { id: start.chats[0]!.id } })).json()
    const m = chat.messages.at(-1)!
    const finished = stage === 'finished'
    const searching = stage === 'searching' || stage === 'quiet search'
    Object.assign(m, { body: '', thinking: '', thoughtTimes: [], state: finished ? 'done' : 'running', steps: [plan, read, ...(searching ? [search] : [])] })
    chat.running = finished ? null : { messageId: m.id, phase: 'reading', from: [], behind: null, calling: null }
    await page.route('**/api/call/chat', route => route.fulfill({ json: chat }))
    await page.locator('.chat-link').first().click()

    const article = answer(page)
    const header = article.getByRole('status').getByRole('button')
    const timeline = article.locator('.steps')
    const running = timeline.getByText('Searching for “blue sails”', { exact: true })
    const checklist = article.getByRole('region', { name: 'What must work' })
    const title = checklist.getByRole('button', { name: 'What must work · 7 points' })
    await expect(header).toHaveText(finished ? /^Worked for / : searching ? 'Searching the web' : 'Reading the result')
    // Current work alone does not mean that its history is expanded.
    await expect(header).toHaveAttribute('aria-expanded', 'false')
    await expect(header).not.toHaveAttribute('aria-controls', /.+/)
    await expect(checklist).toHaveCount(0)
    await expect(timeline.getByText('Read game files')).toHaveCount(0)
    await expect(timeline.getByRole('button', { name: noCount })).toHaveCount(0)
    if (stage === 'searching') await expect(running).toBeVisible()
    else await expect(timeline).toHaveCount(0)
    if (process.env.SHOTS && stage === 'reading') await page.screenshot({ path: `${process.env.SHOTS}/checklist-clean-closed.png` })

    await header.press('Enter')
    await expect(header).toHaveAttribute('aria-expanded', 'true')
    await expect(title).toBeVisible()
    const card = checklist.locator('.plan-card')
    await expect(card).toBeVisible()
    await expect(card.locator('header')).toHaveCount(0)
    await expect(card.getByRole('heading', { name: 'What must work', exact: true })).toHaveCount(0)
    await expect(checklist.getByRole('listitem')).toHaveText(expectedPoints)
    await expect(checklist.getByRole('button', { name: 'Change', exact: true })).toHaveCount(0)
    await expect(article.locator(':scope > .plan-card')).toHaveCount(0)
    await expect(timeline).toHaveText(searching ? /What must work[\s\S]*Read game files[\s\S]*Searching for “blue sails”/ : /What must work[\s\S]*Read game files/)
    await expect(timeline.getByRole('button', { name: noCount })).toHaveCount(0)
    if (searching) await expect(running).toHaveCount(1)
    if (stage === 'reading') {
      if (process.env.SHOTS) for (const colorScheme of ['light', 'dark'] as const) {
        await page.emulateMedia({ colorScheme })
        await header.scrollIntoViewIfNeeded()
        await page.screenshot({ path: `${process.env.SHOTS}/checklist-clean-${colorScheme}.png` })
      }
      await page.setViewportSize({ width: 860, height: 680 })
      await card.scrollIntoViewIfNeeded()
      await expect(card).toBeInViewport({ ratio: 0.99 })
      await expect(checklist.getByRole('listitem').first()).toBeInViewport({ ratio: 1 })
      await expect(checklist.getByRole('listitem').last()).toBeInViewport({ ratio: 1 })
      await expect(card.locator('header')).toHaveCount(0)
      await expect(checklist.getByRole('button', { name: 'Change', exact: true })).toHaveCount(0)
      if (process.env.SHOTS) await page.screenshot({ path: `${process.env.SHOTS}/checklist-clean-narrow.png` })
    }

    // Only the checklist details fold when its own row is selected.
    await title.press('Space')
    await expect(title).toBeVisible()
    await expect(checklist.getByRole('listitem')).toHaveCount(0)
    await expect(card).toHaveCount(0)
    await title.press('Enter')
    await expect(card).toBeVisible()
    await expect(card.locator('header')).toHaveCount(0)
    await expect(checklist.getByRole('button', { name: 'Change', exact: true })).toHaveCount(0)
    await expect(checklist.getByRole('listitem')).toHaveText(expectedPoints)

    await header.press('Space')
    await expect(header).toHaveAttribute('aria-expanded', 'false')
    await expect(checklist).toHaveCount(0)
    if (stage === 'searching') await expect(running).toBeVisible()
    else await expect(timeline).toHaveCount(0)
    await header.press('Enter')
    await expect(title).toBeVisible()
    await expect(timeline.getByRole('button', { name: noCount })).toHaveCount(0)
  })
}

test('the opened history follows a tool into later thinking and folds again at completion', async ({ page, open }) => {
  test.slow()
  await open('strata,tool')
  await ask(page, 'think hard slowly. Use: look_up {"word":"slow"}')
  const article = answer(page)
  const header = article.getByRole('status').getByRole('button')
  const timeline = article.locator('.steps')
  // An explicit choice to open the first thought stays open as this same
  // record moves into its tool and then back into reasoning.
  await expect(header).toHaveText(/^Thinking for /)
  await expect(header).toHaveAttribute('aria-expanded', 'false')
  await header.press('Enter')
  await expect(timeline.getByRole('group', { name: 'Its thoughts' })).toContainText('Thought 1.')
  await expect(timeline.getByRole('button', { name: /^Thinking for / })).toHaveCount(0)
  await expect(header).toHaveText('slow', { timeout: 15_000 })
  await expect(header).toHaveAttribute('aria-expanded', 'true')
  await expect(timeline.getByText('Let me look.')).toBeVisible()
  await expect(timeline.getByRole('button', { name: /^Thought for / })).toHaveCount(1)
  await expect(timeline.getByRole('group', { name: 'Its thoughts' })).toHaveCount(0)
  await header.press('Space')
  await expect(header).toHaveAttribute('aria-expanded', 'false')
  await expect(timeline).toHaveCount(0)
  await header.press('Enter')
  await expect(timeline.getByText('Let me look.')).toBeVisible()
  await expect(header).toHaveText(/^Thinking for /, { timeout: 15_000 })
  await expect(header).toHaveAttribute('aria-expanded', 'true')
  await expect(timeline.getByRole('button', { name: /^Thinking for / })).toBeVisible()
  await expect(timeline.getByRole('button', { name: noCount })).toHaveCount(0)
  await expect(timeline.getByRole('group', { name: 'Its thoughts' })).toHaveCount(0)
  await header.press('Space')
  await expect(header).toHaveAttribute('aria-expanded', 'false')
  await expect(timeline).toHaveCount(0)
  await header.press('Enter')
  await timeline.getByRole('button', { name: /^Thinking for / }).press('Space')
  await expect(timeline.getByRole('group', { name: 'Its thoughts' })).toContainText('Thought 1.')
  await expect(header).toHaveText(/^Worked for /, { timeout: 30_000 })
  await expect(header).toHaveAttribute('aria-expanded', 'false')
  await expect(timeline).toHaveCount(0)
  await header.press('Enter')
  await expect(timeline.getByRole('button', { name: 'slow' })).toBeVisible()
  await expect(timeline.getByRole('button', { name: noCount })).toHaveCount(0)
})
