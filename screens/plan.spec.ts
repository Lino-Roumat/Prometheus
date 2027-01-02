// What must work is written down, tried on the real page, repaired, and shown as a list that is true. See core/src/plan.
import { answer, ask, expect, steps, test } from './run'
import type { Page } from 'playwright/test'
import type { OpenChat, Start, Step } from '../src/types'
import { planOf, pointsOf } from '../src/plan/points'

const list = (page: Page) => answer(page).locator('.steps').getByRole('region', { name: 'What must work' })

/** The checklist is read-only on screen; the core's existing plan mutation still works. */
async function savedPlan(page: Page, address: string) {
  const start: Start = await (await page.request.post(`${address}/api/call/start`, { data: {} })).json()
  const chat: OpenChat = await (await page.request.post(`${address}/api/call/chat`, { data: { id: start.chats[0]!.id } })).json()
  const plan = planOf(chat.messages.at(-1)!)
  expect(plan).not.toBeNull()
  return plan!
}
async function changePlan(page: Page, address: string, id: string, points: string[]) {
  const response = await page.request.post(`${address}/api/call/change_plan`, { data: { id, points } })
  expect(response.ok()).toBe(true)
  const plan: Step = await response.json()
  expect(pointsOf(plan).map(p => p.text)).toEqual(points)
}
async function readOnly(page: Page) {
  await expect(list(page).locator('.plan-card')).toBeVisible()
  await expect(list(page).getByRole('heading', { name: 'What must work' })).toHaveCount(0)
  await expect(list(page).getByRole('button', { name: 'Change', exact: true })).toHaveCount(0)
  await expect(list(page).getByRole('textbox')).toHaveCount(0)
}

/** A game of cards in which a rule does nothing, although the page has no mistake a browser could name. */
const cards = (play: string) => `<!doctype html><html><head><title>Card Clash</title><style>
body { margin: 0; padding: 24px; background: #14182a; color: #eee; font: 16px sans-serif; text-align: center; }
button { padding: 24px 12px; margin: 6px; background: #2b3358; color: #fff; border: 1px solid #6b7bd0; border-radius: 8px; }
</style></head><body><h1>Card Clash</h1><p id="enemy"></p><p id="gold"></p><button id="strike">Strike</button><button id="shop">Sell a card</button>
<script>
/*checks
check({ point: 1, what: 'The hand can be played', read: () => document.querySelectorAll('button').length, act: () => wait(50), want: 'stays' })
check({ point: 2, what: 'A new fight begins fresh', start: async () => { await click('Strike') }, read: () => fight.enemy, act: async () => { begin() }, want: () => fight.enemy === 30 })
check({ point: 3, what: 'Playing Strike takes health from the enemy', read: () => fight.enemy, act: async () => { await click('Strike') }, want: 'falls' })
check({ point: 4, what: 'Gold is still there after closing the game', read: () => document.getElementById('gold').textContent, act: async () => { await click('Sell a card') }, reopen: async () => {} })
*/
/*again
PAGE 3: Strike asks for a damage that no card has.
*/
let fight, gold = Number(localStorage.getItem('gold') ?? 0)
const card = { name: 'Strike', hits: 6 }
function begin() { fight = { enemy: 30 }; show() }
function show() {
  document.getElementById('enemy').textContent = 'Enemy HP ' + fight.enemy
  document.getElementById('gold').textContent = 'Gold ' + gold
}
document.getElementById('strike').onclick = () => { ${play}; show() }
document.getElementById('shop').onclick = () => { gold += 5; localStorage.setItem('gold', gold); show() }
begin()
</script></body></html>`
const WRONG = 'fight.enemy -= card.damage || 0'
const RIGHT = 'fight.enemy -= card.hits'
const WISH = '/build-game Make me a card battle game. It needs:\n- The hand can be played\n- A new fight begins fresh\n- cards that hurt the enemy\n- gold that is kept when I close it\n\n'
const change = (from: string, to: string) => `\`\`\`html cards.html\n<<<<<<< SEARCH\ndocument.getElementById('strike').onclick = () => { ${from}; show() }\n=======\ndocument.getElementById('strike').onclick = () => { ${to}; show() }\n>>>>>>> REPLACE\n\`\`\``
const written = (play: string, told = '') => `${WISH}Write this: Here is your card game.\n\n\`\`\`html cards.html\n${cards(play)}\n\`\`\`${told && `\nwhen told\n${told}`}`

test('a rule that does nothing is found in the page itself and repaired', async ({ page, open }) => {
  test.slow()
  const address = await open('strata')
  // Hold the first real preview result to verify the live read-only list and
  // its preserved core mutation path without racing the simulated model.
  let resume!: () => void
  const checking = new Promise<void>(resolve => { resume = resolve })
  await page.route('**/api/call/page_tried', async route => { await checking; await route.continue() }, { times: 1 })
  try {
    const trying = page.waitForRequest('**/api/call/page_tried', { timeout: 90_000 })
    await ask(page, written(WRONG, `The damage had the wrong name.\n\n${change(WRONG, RIGHT)}`))
    await trying
    const activity = await steps(page)
    await expect(activity.getByRole('button', { name: /steps? done$/ })).toHaveCount(0)
    await expect(list(page).getByRole('button', { name: 'What must work · 4 points' })).toBeVisible()
    await readOnly(page)
    await expect(list(page).getByRole('listitem')).toHaveText([/The hand can be played/, /A new fight begins fresh/, /cards that hurt the enemy/, /gold that is kept when I close it/])
    const plan = await savedPlan(page, address)
    await changePlan(page, address, plan.id, pointsOf(plan).map(p => p.text))
  } finally { resume() }
  await expect(answer(page).locator('.under')).toBeVisible({ timeout: 90_000 })
  await expect(answer(page).getByRole('region', { name: 'What must work' })).toHaveCount(0)
  const timeline = await steps(page)
  await expect(list(page)).toContainText('All 4 points work')
  await expect(timeline).toContainText('Tried 4 points, 1 does not work')
  await expect(timeline).toContainText('Tried 4 points, all of them work')
  const failed = timeline.getByRole('button', { name: 'Tried 4 points, 1 does not work', exact: true })
  await failed.click()
  await expect(failed).toHaveAttribute('aria-expanded', 'true')
  await timeline.getByRole('button', { name: 'cards that hurt the enemy' }).click()
  await expect(timeline).toContainText('Playing Strike takes health from the enemy. It stayed at “30”.')
  await expect(timeline).toContainText('Strike asks for a damage that no card has.')
})

test('what still does not work is on the read-only list, and saved plan changes still appear', async ({ page, open }) => {
  test.slow()
  const address = await open('strata')
  await ask(page, written(WRONG))
  await expect(answer(page).locator('.under')).toBeVisible({ timeout: 90_000 })
  await steps(page)
  await expect(list(page)).toContainText('3 of 4 points work')
  await readOnly(page)
  await list(page).getByRole('button', { name: 'cards that hurt the enemy (doesn’t work)' }).click()
  await expect(list(page)).toContainText('It stayed at “30”.')
  if (process.env.SHOTS) for (const colorScheme of ['light', 'dark'] as const) { await page.emulateMedia({ colorScheme }); await page.screenshot({ path: `${process.env.SHOTS}/plan-${colorScheme}.png` }) }

  // The retired screen editor must not remove the core mutation or its saved evidence.
  const plan = await savedPlan(page, address)
  const points = pointsOf(plan).map(p => p.text).filter(p => p !== 'gold that is kept when I close it')
  await changePlan(page, address, plan.id, [...points, 'a boss at the end'])
  await expect(list(page).getByRole('listitem')).toHaveText([/The hand can be played/, /A new fight begins fresh/, /cards that hurt the enemy/, /a boss at the end/])
  await expect(list(page)).toContainText('2 of 4 points work')
  await readOnly(page)
  // Reopen the same saved conversation after reload, not an unsaved screen draft.
  await page.reload()
  await page.locator('.chat-link').first().click()
  await steps(page)
  await expect(list(page)).toContainText('2 of 4 points work')
  await expect(list(page).getByRole('listitem')).toHaveText([/The hand can be played/, /A new fight begins fresh/, /cards that hurt the enemy/, /a boss at the end/])
  await list(page).getByRole('button', { name: 'cards that hurt the enemy (doesn’t work)' }).click()
  await expect(list(page)).toContainText('It stayed at “30”.')
  await readOnly(page)
})

test.describe('with a name that is there twice', () => {
test.use({ broken: true })
test('what is inside of one function can be reached', async ({ page, open }) => {
  test.slow()
  await open('strata')
  // the second script has a name of the first one, so it can only run as it is
  const [head, script] = cards(RIGHT).replace("read: () => document.querySelectorAll('button').length", 'read: () => document.title').replace("read: () => fight.enemy, act: async () => { await click('Strike') }", "start: () => { fight.enemy = 9 }, read: () => fight.enemy, act: async () => { await click('Strike') }").replace("act: () => wait(50), want: 'stays'", "want: () => document.title === 'Card Clash 1'").split('<script>') as [string, string]
  const game = `${head}<script>(() => {\n'use strict'\n${script.replace('</script>', "})()</script><script>(() => { const card = 1; document.title += ' ' + card })()</script>")}`
  await ask(page, `${WISH}Write this: Here.\n\n\`\`\`html cards.html\n${game}\n\`\`\``)
  await expect(answer(page).locator('.under')).toBeVisible({ timeout: 90_000 })
  await steps(page)
  await expect(list(page)).toContainText('All 4 points work')
  await list(page).getByRole('button', { name: /What must work/ }).click()
  await list(page).getByRole('button', { name: 'cards that hurt the enemy' }).click()
  await expect(list(page)).toContainText('It went from “9” to “3”.')
})
})

test('in a folder the file is repaired the same way', async ({ page, open }) => {
  test.slow()
  await open('strata,wide')
  // " + " stands between two tools for the pretend model
  const game = cards(WRONG).replaceAll(' + ', '+')
  const use = (tool: string, inputs: object) => `${tool} ${JSON.stringify({ path: 'index.html', ...inputs })}`
  await ask(page, `${WISH}Use: ${use('write_file', { text: game })} when told ${use('edit_file', { old_text: WRONG, new_text: RIGHT })}`)
  await expect(answer(page).getByRole('button', { name: 'Copy answer' })).toBeVisible({ timeout: 90_000 })
  await steps(page)
  await expect(list(page)).toContainText('All 4 points work')
  const shown = page.getByRole('complementary', { name: 'Side panel' }).frameLocator('iframe')
  await shown.getByRole('button', { name: 'Strike' }).click()
  await expect(shown.getByText('Enemy HP 24')).toBeVisible()
})
