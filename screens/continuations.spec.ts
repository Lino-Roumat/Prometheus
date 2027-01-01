import type { OpenChat, Start } from '../src/types'
import { answer, ask, expect, test } from './run'

const prompt = 'Use: ask_person {"questions":[{"question":"Which setting?","choices":[{"name":"Sky"},{"name":"Forest"}]}]}'

test('the final footer and the question history still act on their own saved answers', async ({ page, open }) => {
  test.slow()
  await open('strata')
  await ask(page, prompt)
  await answer(page).getByRole('button', { name: 'Forest' }).click()
  const turn = page.getByRole('article')
  await expect(turn).toHaveCount(1)
  await expect(turn).toContainText('I found: The person answered')
  const footer = turn.locator(':scope > .under')
  await footer.getByRole('button', { name: 'Copy answer' }).click()
  expect(await page.evaluate(() => navigator.clipboard.readText())).toContain('The person answered')
  // A branch made from the final answer includes both segments. Opening it does
  // not break the group when the core has copied and remapped the message IDs.
  await footer.getByRole('button', { name: 'Branch from here' }).click()
  await expect(page.getByRole('note')).toContainText('Branched from')
  await expect(turn).toHaveCount(1)
  await expect(turn).toContainText('I found: The person answered')
  await page.getByRole('note').getByRole('button').click()
  await turn.getByRole('button', { name: /^Worked for/ }).click()
  const questions = turn.getByRole('button', { name: 'Asked you a question' })
  await questions.click()
  await expect(turn.getByLabel('Your answers').locator('dd')).toHaveText(['Forest'])
  await expect(turn.locator('.under')).toHaveCount(1)
  await expect(turn.locator('.steps .under, .steps .speed')).toHaveCount(0)
  await expect(turn.locator('.former-model')).toHaveCount(0)
  const menu = page.locator('.menu.popup')
  await questions.click({ button: 'right' })
  await menu.getByRole('button', { name: 'Copy', exact: true }).click()
  expect(await page.evaluate(() => navigator.clipboard.readText())).toBe('Let me look.')
  await questions.press('Shift+F10')
  await expect(menu.getByRole('button', { name: 'Copy', exact: true })).toBeFocused()
  await page.keyboard.press('Escape')
  await expect(questions).toBeFocused()
  await questions.press('Shift+F10')
  await menu.getByRole('button', { name: 'Try again' }).click()
  const dialog = page.getByRole('dialog')
  await expect(dialog).toBeVisible()
  await dialog.getByRole('button', { name: 'Cancel' }).click()
  // Also exercise a real Chromium touch hold at the existing disclosure. It
  // opens the previous answer menu, not a second toolbar or a collapsed card.
  await questions.scrollIntoViewIfNeeded()
  const bounds = (await questions.boundingBox())!
  const finger = await page.context().newCDPSession(page)
  await finger.send('Emulation.setTouchEmulationEnabled', { enabled: true })
  await finger.send('Input.dispatchTouchEvent', { type: 'touchStart', touchPoints: [{ x: bounds.x + bounds.width / 2, y: bounds.y + bounds.height / 2 }] })
  await expect(menu).toBeVisible()
  await finger.send('Input.dispatchTouchEvent', { type: 'touchEnd', touchPoints: [] })
  await expect(menu.getByRole('button', { name: 'Branch from here' })).toBeVisible()
  await page.keyboard.press('Escape')
  await expect(questions).toHaveAttribute('aria-expanded', 'true')
  await finger.send('Emulation.setTouchEmulationEnabled', { enabled: false })
  await finger.detach()
  await questions.click({ button: 'right' })
  await menu.getByRole('button', { name: 'Branch from here' }).click()
  await expect(page.getByRole('note')).toContainText('Branched from')
  await expect(turn).toHaveCount(1)
  await expect(turn).not.toContainText('I found: The person answered')
  await expect(turn).toContainText('Let me look.')
})

test('continuation thinking opens one chronological timeline for repeated question cards', async ({ page, open }) => {
  const address = await open('strata')
  await ask(page, prompt)
  await answer(page).getByRole('button', { name: 'Forest' }).click()
  await expect(answer(page)).toContainText('I found: The person answered')
  await expect(answer(page).locator(':scope > .under')).toBeAttached()
  await page.getByRole('button', { name: 'Settings' }).click()
  const start: Start = await (await page.request.post(`${address}/api/call/start`, { data: {} })).json()
  const chat: OpenChat = await (await page.request.post(`${address}/api/call/chat`, { data: { id: start.chats[0]!.id } })).json()
  const [user, first, marker, next] = chat.messages
  user!.body = 'Help me plan a small forest adventure.'
  expect(marker!.writtenBy).toBe('answers')
  // Freeze the next streaming instant; no racing a model or manufacturing a
  // combined message. Each record (including these two question rounds) has its own offsets.
  const secondId = 'another-question'
  const firstAsk = first!.steps.find(s => s.tool === 'ask_person')!
  const craft = '\n\n```js helper.js\nconst turn = 1;\nexport { turn };\n```'
  first!.body += craft
  firstAsk.bodyAt = first!.body.length
  first!.leftOut = 2
  const another = { ...first!, id: secondId, parentId: marker!.id, body: 'One more detail.', leftOut: 0,
    steps: [{ ...firstAsk, id: 'another-step', bodyAt: 'One more detail.'.length,
      shown: { questions: [{ question: 'Which season?', choices: [{ name: 'Spring' }] }], answers: [{ picked: [0] }] } }] }
  const follow = { ...marker!, id: 'another-marker', parentId: secondId }
  next!.parentId = follow.id
  next!.state = 'running'
  next!.body = ''
  next!.thinking = 'Checking the forest details.'
  next!.thoughtTimes = []
  next!.steps = []
  chat.messages.splice(3, 0, another, follow)
  chat.running = { messageId: next!.id, phase: 'reading', calling: null, behind: null, from: [] }
  await page.route('**/api/call/chat', route => route.fulfill({ json: chat }))
  await page.locator('.chat-link').first().click()
  const turn = page.getByRole('article')
  await expect(turn).toHaveCount(1)
  await expect(turn.locator('.status')).toHaveCount(1)
  await expect(turn.getByRole('button', { name: /helper.js/ })).toBeVisible()
  await expect(turn.getByText(/2 oldest messages/)).toBeVisible()
  const header = turn.getByRole('status').getByRole('button', { name: /^Thinking for/ })
  await header.press('Enter')
  const timeline = turn.locator('.steps')
  const asks = timeline.getByRole('button', { name: 'Asked you a question' })
  await expect(asks).toHaveCount(2)
  await expect(timeline).toHaveText(/Asked you a question[\s\S]*One more detail\.[\s\S]*Asked you a question[\s\S]*Thinking for/)
  await asks.last().press('Enter')
  await expect(turn.getByLabel('Your answers').locator('dd')).toHaveText(['Spring'])
  const current = timeline.getByRole('button', { name: /^Thinking for/ })
  await expect(current).toHaveAttribute('aria-expanded', 'false')
  // Read in one browser tick: the header and the activity must share one timer.
  expect(await header.evaluate(el => el.textContent === el.closest('article')!.querySelector('button.step[data-now="true"]')?.textContent)).toBe(true)
  await current.press('Space')
  await expect(timeline.getByRole('group', { name: 'Its thoughts' })).toHaveText('Checking the forest details.')
  await current.press('Space')
  if (process.env.SHOTS) await page.screenshot({ path: `${process.env.SHOTS}/question-history-clean-live.png` })
})

test('a cloud question resumed locally keeps its author, guarded claim and continuation error', async ({ page, open }) => {
  const address = await open('strata')
  await ask(page, prompt)
  await answer(page).getByRole('button', { name: 'Forest' }).click()
  await expect(answer(page)).toContainText('I found: The person answered')
  await expect(answer(page).locator(':scope > .under')).toBeAttached()
  await page.getByRole('button', { name: 'Settings' }).click()
  const start: Start = await (await page.request.post(`${address}/api/call/start`, { data: {} })).json()
  const chat: OpenChat = await (await page.request.post(`${address}/api/call/chat`, { data: { id: start.chats[0]!.id } })).json()
  const first = chat.messages[1]!, last = chat.messages.at(-1)!
  Object.assign(first, { model: 'cloud/atlas', modelName: 'Atlas', place: 'cloud', usage: null, body: 'I opened the pull request.' })
  first.steps.find(s => s.tool === 'ask_person')!.bodyAt = first.body.length
  Object.assign(last, { state: 'failed', body: '', problem: { code: 'step_limit', detail: 'Continuation reached its tool limit.' } })
  await page.route('**/api/call/chat', route => route.fulfill({ json: chat }))
  await page.locator('.chat-link').first().click()
  const turn = page.getByRole('article')
  await expect(turn).toHaveCount(1)
  await expect(turn.locator('.status')).toHaveCount(1)
  const older = turn.locator('.earlier-record')
  await expect(older.getByText('Earlier work: Atlas · Cloud')).toBeVisible()
  await expect(older.locator('summary')).toHaveText('Model response · pull request unconfirmed')
  await expect(older.getByText(first.body)).not.toBeVisible()
  await expect(turn.getByRole('alert')).toContainText('Continuation reached its tool limit.')
  await turn.getByRole('button', { name: 'Something went wrong', exact: true }).press('Enter')
  const history = turn.locator('.steps')
  await expect(history.getByText('Earlier work: Atlas · Cloud')).toBeVisible()
  await expect(history.getByText(first.body)).toHaveCount(0)
  await older.locator('summary').click()
  await expect(older.getByText(first.body)).toBeVisible()
})

test('reading after a question card reveals its earlier plan and answers in one timeline', async ({ page, open }) => {
  const address = await open('strata')
  await ask(page, prompt)
  await answer(page).getByRole('button', { name: 'Forest' }).click()
  await expect(answer(page)).toContainText('I found: The person answered')
  await expect(answer(page).locator(':scope > .under')).toBeAttached()
  await page.getByRole('button', { name: 'Settings' }).click()
  const start: Start = await (await page.request.post(`${address}/api/call/start`, { data: {} })).json()
  const chat: OpenChat = await (await page.request.post(`${address}/api/call/chat`, { data: { id: start.chats[0]!.id } })).json()
  const first = chat.messages[1]!, last = chat.messages.at(-1)!
  const plan = { ...first.steps[0]!, id: 'prior-plan', tool: 'plan', round: 0, state: 'done' as const, bodyAt: 0, thinkingAt: 0, shown: { points: [{ text: 'Start in the forest' }, { text: 'Find the path home' }] } }
  first.steps.unshift(plan)
  Object.assign(last, { state: 'running', body: '', thinking: '', thoughtTimes: [], steps: [{ ...plan, id: 'continued-read', round: 1, tool: 'lookup', shown: { title: 'Read the map', detail: 'Map of the forest' } }] })
  chat.running = { messageId: last.id, phase: 'reading', from: [], behind: null, calling: null }
  await page.route('**/api/call/chat', route => route.fulfill({ json: chat }))
  await page.locator('.chat-link').first().click()
  const turn = page.getByRole('article')
  await expect(turn).toHaveCount(1)
  const header = turn.getByRole('status').getByRole('button', { name: 'Reading the result' })
  const timeline = turn.locator('.steps')
  await expect(header).toHaveAttribute('aria-expanded', 'false')
  await expect(timeline).toHaveCount(0)
  await header.press('Enter')
  await expect(timeline).toHaveText(/What must work · 2 points[\s\S]*Asked you a question[\s\S]*Read the map/)
  await expect(timeline.getByRole('button', { name: /steps? done$/ })).toHaveCount(0)
  const priorPlan = timeline.getByRole('button', { name: 'What must work · 2 points' })
  await expect(priorPlan).toHaveAttribute('aria-expanded', 'false')
  await priorPlan.press('Enter')
  await expect(timeline.getByRole('region', { name: 'What must work' }).getByRole('heading', { name: 'What must work' })).toHaveCount(0)
  await expect(timeline.getByRole('region', { name: 'What must work' }).getByRole('button', { name: 'Change', exact: true })).toHaveCount(0)
  await expect(timeline.getByRole('region', { name: 'What must work' }).getByRole('listitem')).toHaveText(['Start in the forest (not tried yet)', 'Find the path home (not tried yet)'])
  await timeline.getByRole('button', { name: 'Asked you a question' }).press('Enter')
  await expect(timeline.getByLabel('Your answers').locator('dd')).toHaveText(['Forest'])
  await expect(timeline.locator('.under')).toHaveCount(0)
  await header.press('Space')
  await expect(timeline).toHaveCount(0)
})

test('answering an open question card starts the new saved response with folded history', async ({ page, open }) => {
  await open('strata')
  // The fake model retains "leisurely" from the actual original request even
  // after the automatic answer marker, giving the new record a real reading phase.
  await ask(page, `leisurely slowly ${prompt}`)
  const turn = page.getByRole('article')
  const header = turn.getByRole('status').getByRole('button')
  const timeline = turn.locator('.steps')
  const forest = turn.getByRole('button', { name: 'Forest' })
  await expect(forest).toBeVisible()
  await expect(header).toHaveText('Has a question for you')
  await header.press('Enter')
  await expect(header).toHaveAttribute('aria-expanded', 'true')
  await expect(timeline.getByRole('button', { name: /^Thought for / })).toBeVisible()
  const original = await turn.getAttribute('data-message')
  // A marker on the actual article verifies the UI has not been remounted.
  await turn.evaluate(el => el.setAttribute('data-existing-article', 'yes'))
  await forest.click()
  await expect.poll(() => turn.getAttribute('data-message')).not.toBe(original)
  await expect(turn).toHaveCount(1)
  await expect(turn).toHaveAttribute('data-existing-article', 'yes')
  // Check both properties in the same live render: finishing must not make a
  // wrongly reopened history look as if it started folded.
  await expect.poll(() => header.evaluate(el => [el.getAttribute('data-live'), el.getAttribute('aria-expanded')])).toEqual(['true', 'false'])
  await expect(header).toHaveText(/Reading your answers|Thinking for|Answering/)
  await expect(timeline.getByRole('button', { name: 'Asked you a question' })).toHaveCount(0)
  await header.press('Enter')
  await expect(timeline.getByRole('button', { name: 'Asked you a question' })).toBeVisible()
  await expect(timeline.getByRole('button', { name: /steps? done$/ })).toHaveCount(0)
  await expect(turn).toContainText('I found: The person answered')
  await expect(header).toHaveText(/^Worked for /)
  await expect(timeline).toHaveCount(0)
})
