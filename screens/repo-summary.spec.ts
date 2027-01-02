import type { Locator, Page } from 'playwright/test'
import type { Changes, OpenChat, Start, Step } from '../src/types'
import { boat, card, uses } from './boat'
import { answer, ask, expect, test } from './run'

const workOf = (page: Page) => page.getByRole('region', { name: 'Repository work' })
const workRow = (turn: Locator) => turn.getByRole('button', { name: /^Repository work/ })
async function showHistory(turn: Locator) {
  const status = turn.locator('.step-line')
  if (await status.getAttribute('aria-expanded') !== 'true') await status.click()
  await expect(status).toHaveAttribute('aria-expanded', 'true')
}
async function openWork(turn: Locator) {
  await showHistory(turn)
  const row = workRow(turn)
  await expect(row).toHaveCount(1)
  if (await row.getAttribute('aria-expanded') !== 'true') await row.click()
  await expect(row).toHaveAttribute('aria-expanded', 'true')
  await expect(turn.locator('.steps').getByRole('region', { name: 'Repository work' })).toBeVisible()
  return row
}
const question = (words: string, choice: string) => ({ questions: [{ question: words, choices: [{ name: choice }, { name: 'Other' }] }] })
const where = question('Where should the boat go?', 'Forest')
const projectWarning = 'Some project file content was not included automatically. The model was given only a selection.'

async function saved(page: Page, address: string) {
  const start: Start = await (await page.request.post(`${address}/api/call/start`, { data: {} })).json()
  const id = await answer(page).getAttribute('data-message')
  let chat!: OpenChat
  await expect.poll(async () => {
    chat = await (await page.request.post(`${address}/api/call/chat`, { data: { id: start.chats[0]!.id } })).json()
    return [chat.running, chat.messages.at(-1)?.id]
  }).toEqual([null, id])
  return chat
}

/** A saved read is pinned after a real chat has been made. The usual navigation
 * and rendering remain live; only evidence that would require rare conditions
 * in the pretend model (long files, older records and failed sends) is supplied. */
async function openSavedChat(page: Page) {
  const nav = page.getByRole('navigation', { name: 'Main' })
  await expect(nav.getByRole('button', { name: 'My boat', exact: true })).toBeVisible()
  const show = nav.getByRole('button', { name: 'Show the conversations in My boat', exact: true })
  if (await show.isVisible()) await show.click()
  // This project has exactly one chat. Its name can change while the model
  // names it, so open the single row in its actual conversation group.
  const row = nav.getByRole('group', { name: 'Conversations in My boat' }).locator('.chat-link')
  await expect(row).toHaveCount(1)
  await row.click()
}

async function reopen(page: Page, chat: OpenChat) {
  await page.getByRole('button', { name: 'Settings', exact: true }).click()
  await page.route('**/api/call/chat', route => {
    expect(route.request().postDataJSON().id).toBe(chat.chat.id)
    return route.fulfill({ json: chat })
  })
  await openSavedChat(page)
}

const complete = (page: Page) => expect(answer(page).locator(':scope > .under')).toBeVisible({ timeout: 15_000 })

async function chooseForest(page: Page) {
  const before = await answer(page).getAttribute('data-message')
  await answer(page).getByRole('button', { name: 'Forest' }).click()
  await expect(answer(page)).not.toHaveAttribute('data-message', before!)
  await complete(page)
}

test('question-only records in a linked repository have no work card and only one of each warning per turn', async ({ page, open }) => {
  test.slow()
  const address = await open('strata,github')
  await boat(page)
  await ask(page, uses(['ask_person', where]))
  await chooseForest(page)
  await expect(page.getByRole('article')).toHaveCount(1)
  await showHistory(answer(page))
  await expect(workRow(answer(page))).toHaveCount(0)
  await expect(workOf(page)).toHaveCount(0)

  // Another real question is independent even if it meets the same file limit.
  const before = await answer(page).getAttribute('data-message')
  await ask(page, 'What else should I know?')
  await expect(answer(page)).not.toHaveAttribute('data-message', before!)
  await complete(page)
  const chat = await saved(page, address)
  const records = chat.messages.filter(m => m.role === 'assistant')
  expect(records).toHaveLength(3)
  for (const m of records) m.filesLeft = { partial: 4, pictures: 0 }
  records[1]!.filesLeft = { partial: 4, attached: 1, pictures: 1 }
  records[0]!.leftOut = 2
  records[1]!.factsLeft = 1
  await reopen(page, chat)
  const turns = page.getByRole('article')
  const verify = async () => {
    await expect(turns).toHaveCount(2)
    await showHistory(turns.first())
    await expect(workRow(turns.first())).toHaveCount(0)
    await expect(workOf(page)).toHaveCount(0)
    await expect(turns.first().getByText(projectWarning, { exact: true })).toHaveCount(1)
    await expect(turns.first()).toContainText('What you added is longer than the model’s memory')
    await expect(turns.first()).toContainText('1 picture in the project could not be shown to this model.')
    await expect(turns.first()).toContainText('the 2 oldest messages were left out')
    await expect(turns.first()).toContainText('One saved fact was not included automatically in this answer.')
    await expect(turns.last().getByText(projectWarning, { exact: true })).toHaveCount(1)
  }
  await verify()
  if (process.env.SHOTS) {
    await turns.first().scrollIntoViewIfNeeded()
    await page.screenshot({ path: `${process.env.SHOTS}/question-only-repository.png` })
  }
  await page.reload()
  await openSavedChat(page)
  await verify()
})

test('real repository work remains one truthful timeline summary through a question continuation and independent answers', async ({ page, open }) => {
  test.slow()
  await open('strata,github')
  await boat(page)
  await ask(page, 'leisurely ' + uses(
    ['read_file', { path: 'src/sail.js' }], ['ask_person', where],
    ['read_github', { number: 7, part: 'checks' }],
    ['write_file', { path: 'src/flag.js', text: 'export const colour = "blue"\n' }],
    ['open_pull_request', { title: 'Raise a flag', about: 'A blue flag.' }],
  ))
  const turn = page.getByRole('article')
  const work = workOf(page)
  const forest = turn.getByRole('button', { name: 'Forest' })
  await expect(forest).toBeVisible({ timeout: 15_000 })
  // The pending question belongs to an active record; its completed work
  // enters the summary once the answer marker begins the continuation.
  await expect(work).toHaveCount(0)
  const original = await turn.getAttribute('data-message')
  await forest.click()
  await expect(turn).not.toHaveAttribute('data-message', original!)
  await expect(turn.locator('.step-line')).toHaveAttribute('data-live', 'true')
  await expect(workRow(turn)).toHaveCount(0)
  await expect(work).toHaveCount(0)
  await openWork(turn)
  await expect(work).toHaveCount(1)
  await expect(work).toContainText('Completed parts so far.')
  await expect(workRow(turn)).toHaveText('Repository work · 1 tool call')
  await expect(work.locator('[data-work-record]')).toHaveAttribute('data-work-record', original!)
  await expect(work).toContainText('src/sail.js')
  await expect(work).not.toContainText('0 files changed')
  await expect(card(page).getByRole('heading')).toHaveText('Open a pull request?', { timeout: 15_000 })
  await expect(work).toHaveCount(1)
  await expect(workRow(turn)).toHaveText('Repository work · 1 tool call')
  await card(page).getByRole('button', { name: 'Send to GitHub' }).click()
  await expect(turn.getByRole('region', { name: 'Sent to GitHub' })).toContainText('Pull request #9', { timeout: 15_000 })
  await complete(page)
  await expect(workRow(turn)).toHaveCount(0)
  await expect(work).toHaveCount(0)
  await expect(turn.getByRole('region', { name: 'What changed' })).toContainText('src/flag.js')
  await showHistory(turn)
  const row = workRow(turn)
  await expect(row).toHaveText('Repository work · 4 tool calls')
  await expect(row).toHaveAttribute('aria-expanded', 'false')
  await expect(work).toHaveCount(0)
  await row.press('Enter')
  await expect(row).toHaveAttribute('aria-expanded', 'true')
  await expect(work).toHaveCount(1)
  await expect(work).not.toContainText('Completed parts so far.')
  const parts = work.locator('.repo-part')
  await expect(parts).toHaveCount(2)
  await expect(parts.first()).toHaveAttribute('data-work-record', original!)
  await expect(parts.last()).toHaveAttribute('data-work-record', (await turn.getAttribute('data-message'))!)
  await expect(parts.first()).toContainText('src/sail.js')
  await expect(parts.last()).not.toContainText('src/flag.js')
  await expect(work).not.toContainText('files changed')
  await expect(parts.last()).toContainText('2 test runs, 1 failed')
  await expect(parts.last()).toContainText('GitHub confirmed pull request #9')
  await row.press('Enter')
  await expect(work).toHaveCount(0)

  // The same timeline row opens with a stationary screen tap.
  await page.setViewportSize({ width: 860, height: 680 })
  const summary = row
  await summary.scrollIntoViewIfNeeded()
  const b = (await summary.boundingBox())!
  const finger = await page.context().newCDPSession(page)
  await finger.send('Emulation.setTouchEmulationEnabled', { enabled: true })
  await finger.send('Input.dispatchTouchEvent', { type: 'touchStart', touchPoints: [{ x: b.x + 12, y: b.y + b.height / 2 }] })
  await finger.send('Input.dispatchTouchEvent', { type: 'touchEnd', touchPoints: [] })
  await expect(row).toHaveAttribute('aria-expanded', 'true')
  await expect(parts.first()).toContainText('src/sail.js')
  await expect(parts.last()).toContainText('GitHub confirmed pull request #9')
  await finger.send('Emulation.setTouchEmulationEnabled', { enabled: false })
  await finger.detach()
  const bounds = (await work.boundingBox())!
  expect(bounds.x).toBeGreaterThanOrEqual(0)
  expect(bounds.x + bounds.width).toBeLessThanOrEqual(860)
  if (process.env.SHOTS) {
    await page.setViewportSize({ width: 1440, height: 900 })
    await work.scrollIntoViewIfNeeded()
    await page.screenshot({ path: `${process.env.SHOTS}/grouped-repository-work-light.png` })
    await page.emulateMedia({ colorScheme: 'dark' })
    await page.setViewportSize({ width: 860, height: 680 })
    await work.scrollIntoViewIfNeeded()
    await page.screenshot({ path: `${process.env.SHOTS}/grouped-repository-work-narrow-dark.png` })
  }

  const previous = await turn.getAttribute('data-message')
  await ask(page, uses(['read_file', { path: 'src/flag.js' }]))
  await expect(answer(page)).not.toHaveAttribute('data-message', previous!)
  await complete(page)
  const turns = page.getByRole('article')
  await expect(turns).toHaveCount(2)
  await openWork(turns.first())
  await openWork(turns.last())
  await expect(workOf(page)).toHaveCount(2)
  await expect(workRow(turns.first())).toHaveText('Repository work · 4 tool calls')
  await expect(workRow(turns.last())).toHaveText('Repository work · 1 tool call')
  await turns.first().locator('.step-line').click()
  await expect(turns.first().locator('.repo-work')).toHaveCount(0)
  await expect(turns.last().locator('.repo-work')).toBeVisible()
})

const history = (id: string, tool: string, shown: object, state: Step['state'] = 'done', round = 1): Step => ({
  id, tool, shown, state, round, bodyAt: 0, thinkingAt: 0, totalMs: 200,
})
const edits = (state: Changes['state'], path: string): Changes => ({ state, cutShort: false, leftOut: {}, changes: [{ path, kind: 'changed' }] })

test('saved parts distinguish commands, undo, checks and confirmed receipts from unsupported claims', async ({ page, open }) => {
  test.slow()
  const address = await open('strata,github')
  await boat(page)
  await ask(page, uses(['ask_person', where]))
  await chooseForest(page)
  const chat = await saved(page, address)
  const [first, last] = chat.messages.filter(m => m.role === 'assistant')
  const asked = first!.steps.find(s => s.tool === 'ask_person')!
  Object.assign(first!, { body: '', thinking: '', thoughtTimes: [], changes: edits('undone', 'src/sail.js'), steps: [
    history('older-read', 'read_file', { path: 'src/sail.js', from: 1, to: 1, of: 2 }),
    history('older-run', 'run', { command: 'check first', program: 2 }),
    history('older-check', 'read_github', { part: 'checks', number: 7, count: 2, failed: 1 }),
    history('older-receipt', 'open_pull_request', { title: 'First flag', repo: 'lino/boat', number: 9, sent: true, url: 'https://github.com/lino/boat/pull/9' }),
    { ...asked, bodyAt: 0, thinkingAt: 0, round: 2 },
  ] })
  Object.assign(last!, { body: 'I opened the pull request.', thinking: '', thoughtTimes: [], changes: edits('done', 'src/flag.js'), steps: [
    history('later-run', 'run', { command: 'check next', program: 2 }),
    history('later-exit', 'check_program', { program: 2, code: 1 }, 'failed'),
    history('later-refusal', 'run', { command: 'send' }, 'refused'),
    history('later-check', 'read_github', { part: 'checks', number: 7, count: 2 }),
    history('later-send', 'open_pull_request', { title: 'Unconfirmed', sent: false, problem: { code: 'github_unconfirmed' } }, 'failed'),
    history('unrelated-failure', 'use_skill', { skill: 'other' }, 'failed'),
  ] })
  await reopen(page, chat)
  const turn = page.getByRole('article'), work = workOf(page)
  await expect(turn).toHaveCount(1)
  await expect(work).toHaveCount(0)
  await openWork(turn)
  await expect(work).toHaveCount(1)
  await expect(workRow(turn)).toHaveText('Repository work · 9 tool calls')
  const earlier = work.locator('[data-work-record]').first(), later = work.locator('[data-work-record]').last()
  await expect(earlier).toHaveAttribute('data-work-record', first!.id)
  await expect(later).toHaveAttribute('data-work-record', last!.id)
  await expect(earlier).toContainText('Restored src/sail.js')
  await expect(turn.locator('.earlier-record .changed.undone')).toBeVisible()
  await expect(turn.getByRole('region', { name: 'What changed' })).toContainText('src/flag.js')
  await expect(earlier).toContainText('2 test runs, 1 failed')
  await expect(later).toContainText('2 test runs, all well')
  await expect(later).toContainText('2 steps failed, stopped or incomplete.')
  await expect(later).toContainText('1 step declined.')
  await expect(earlier).toContainText('GitHub confirmed pull request #9')
  await expect(later).toContainText('Branch sent to GitHub. Pull request not confirmed')
  await expect(later).not.toContainText('GitHub confirmed pull request #9')
  await expect(earlier.getByText('check first · No confirmed result', { exact: true })).toBeVisible()
  await expect(earlier.getByText('src/sail.js · Lines 1 to 1 of 2', { exact: true })).toBeVisible()
  await expect(later.getByText('check next · Exit code 1', { exact: true })).toBeVisible()
  await expect(later.getByText('send · Declined', { exact: true })).toBeVisible()
  const sent = turn.getByRole('region', { name: 'Sent to GitHub' })
  await expect(sent).toHaveCount(1)
  await expect(turn.locator('.earlier-record').getByRole('region', { name: 'Sent to GitHub' })).toContainText('Pull request #9')
  await expect(turn.locator('.repo-response summary')).toHaveText('Model response · pull request unconfirmed')
  await expect(turn.getByText('I opened the pull request.', { exact: true })).toBeHidden()
  await turn.locator('.repo-response summary').click()
  await expect(turn.getByText('I opened the pull request.', { exact: true })).toBeVisible()
  await expect(turn.locator('.earlier-record .changed.undone')).toBeVisible()
  await expect(turn.getByRole('region', { name: 'What changed' })).toContainText('src/flag.js')

  // The timeline row is a summary, not a joined Message. Its earlier context
  // menu must address the earlier real record; the final part uses the current
  // answer's menu. Capture the normal branch request without making a new chat
  // from this fixture's deliberately unusual saved evidence.
  await page.route('**/api/call/branch', route => route.fulfill({ json: null }))
  const menu = page.locator('.menu.popup')
  const openMenu = async (part: Locator) => {
    const title = part.locator('.repo-part-title')
    // Scrolling its owner intentionally closes an open menu. Scroll to the
    // row first, as a person would, instead of scrolling with the right-click.
    await title.scrollIntoViewIfNeeded()
    await expect(title).toBeInViewport({ ratio: 1 })
    await title.click({ button: 'right' })
  }
  for (const [part, id] of [[earlier, first!.id], [later, last!.id]] as const) {
    await openMenu(part)
    await expect(menu).toHaveCount(1)
    const request = page.waitForRequest('**/api/call/branch')
    await menu.getByRole('button', { name: 'Branch from here' }).click()
    expect((await request).postDataJSON()).toEqual({ id })
    await expect(menu).toHaveCount(0)
  }
  await openMenu(earlier)
  await menu.getByRole('button', { name: 'Try again' }).click()
  const retry = page.getByRole('dialog', { name: 'Write this answer again?' })
  await expect(retry).toContainText('everything that came after it')
  await retry.getByRole('button', { name: 'Cancel' }).click()
  await expect(turn.locator('.under')).toHaveCount(1)
  await expect(work).toHaveCount(1)
})

test('a saved repository change with no steps still has accessible history', async ({ page, open }) => {
  test.slow()
  const address = await open('strata,github')
  await boat(page)
  await ask(page, 'Check the boat')
  await complete(page)
  const chat = await saved(page, address)
  const m = chat.messages.at(-1)!
  Object.assign(m, { thinking: '', thoughtTimes: [], steps: [], changes: edits('done', 'src/sail.js') })
  await reopen(page, chat)
  const turn = answer(page)
  await expect(workRow(turn)).toHaveCount(0)
  await expect(turn.getByRole('region', { name: 'What changed' })).toContainText('src/sail.js')
  await openWork(turn)
  await expect(workRow(turn)).toHaveText('Repository work')
  await expect(workOf(page)).toContainText('1 recorded path')
  await expect(turn.getByRole('region', { name: 'What changed' })).toContainText('src/sail.js')
})
