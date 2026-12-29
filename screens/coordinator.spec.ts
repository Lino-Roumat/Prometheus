import type { Page } from 'playwright/test'
import { answer, ask, expect, test, unfold } from './run'

const side = (page: Page) => page.getByRole('navigation', { name: 'Main' })
const tree = (page: Page, name: string) => side(page).getByRole('group', { name: 'Conversations in Video game' }).locator('.chat-link').filter({ hasText: name })
const started = (page: Page) => page.getByRole('region', { name: 'Threads that were started' })
const give = (...jobs: [string, string][]) => `Use: start_threads ${JSON.stringify({ threads: jobs.map(([name, job]) => ({ name, job })) })}`
const wonders = (question: string) => `Use: ask_coordinator ${JSON.stringify({ question })}`

async function game(page: Page) {
  await side(page).getByRole('button', { name: 'Projects', exact: true }).click()
  await page.getByRole('button', { name: 'New project' }).first().click()
  await page.getByRole('dialog').getByLabel('Name').fill('Video game')
  await page.getByRole('dialog').getByRole('button', { name: 'Create' }).click()
}

test('a thread asks the main chat, which decides, and both show it', async ({ page, open }) => {
  await open('strata')
  await game(page)
  await ask(page, give(['Act one', wonders('What is the hero called? Write this: Her name is Kai.')], ['Act two', 'slowly']))
  await page.getByRole('button', { name: 'Start 2 threads' }).click()
  const wondering = page.getByRole('group', { name: 'A thread asked for a decision' })
  await expect(wondering).not.toContainText('What is the hero called?')
  await expect(await unfold(wondering)).toContainText('“Act one” asked this conversation')
  await expect(wondering).toContainText('What is the hero called?')
  await expect(page.getByRole('group', { name: /threads? came back/ })).toBeVisible({ timeout: 15_000 })
  await wondering.getByRole('button', { name: /^Open: “Act one”/ }).click()
  await expect(page.locator('.topbar-title')).toHaveText('Video gameAct one')
  const asked = page.getByRole('group', { name: 'Asked the main chat', exact: true })
  await unfold(asked)
  await expect(asked).toContainText('What is the hero called?')
  await expect(asked).not.toContainText('The answer comes here by itself.')
  await expect(await unfold(page.getByRole('group', { name: 'Answer from the main chat' }))).toContainText('Her name is Kai.')
  // the one beside it was told
  await tree(page, 'Act two').click()
  await expect(await unfold(page.getByRole('group', { name: 'Told by the main chat' }))).toContainText('The decision: Her name is Kai.')
})

test('a thread waits while the main chat asks the person, and goes on after a click', async ({ page, open }) => {
  await open('strata')
  await game(page)
  const card = JSON.stringify({ questions: [{ question: 'What is she called?', choices: ['Kai', 'Ada'] }] })
  await ask(page, give(['Act one', wonders(`Use: ask_person ${card} when told nothing`).replace(' when ', ' \\u0077hen ')]))
  await page.getByRole('button', { name: 'Start 1 thread' }).click()
  await expect(page.getByRole('button', { name: 'Kai' })).toBeVisible()
  await expect(started(page).getByRole('button', { name: /^Act one/ })).toContainText('Waits for an answer')
  await tree(page, 'Act one').click()
  await expect(await unfold(page.getByRole('group', { name: 'Asked the main chat and waits for the answer' }))).toContainText('The answer comes here by itself.')
  await tree(page, 'Main chat').click()
  await page.getByRole('button', { name: 'Kai' }).click()
  await expect(page.getByRole('group', { name: /threads? came back/ })).toBeVisible({ timeout: 15_000 })
  await tree(page, 'Act one').click()
  await expect(await unfold(page.getByRole('group', { name: 'Answer from the main chat' }))).toContainText('What is she called? Kai')
})

test('the main chat tells a conversation of a change, and it shows with the next question there', async ({ page, open }) => {
  await open('strata')
  await game(page)
  await page.getByRole('button', { name: 'New conversation', exact: true }).first().click()
  await ask(page, 'Write this: The hero is red.')
  await expect(answer(page)).toContainText('The hero is red.')
  await page.locator('.topbar-title').getByRole('button', { name: 'Video game' }).click()
  await ask(page, `Use: tell_conversations ${JSON.stringify({ message: 'The hero is green now.' })}`)
  await expect(answer(page)).toContainText('for the next question there')
  await side(page).getByRole('group', { name: 'Conversations in Video game' }).locator('.chat-link').nth(1).click()
  await expect(page.getByText('The hero is green now.')).toHaveCount(0)
  await ask(page, 'Write this: Paint.')
  await expect(answer(page)).toContainText('Paint.')
  const told = page.getByRole('group', { name: 'Told by the main chat' })
  await expect(await unfold(told)).toContainText('The hero is green now.')
  await told.getByRole('button', { name: 'Open: The main chat told this conversation' }).click()
  await expect(page.locator('.topbar-title')).toHaveText('Video gameMain chat')
})
