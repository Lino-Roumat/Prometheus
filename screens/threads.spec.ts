import type { Page } from 'playwright/test'
import { answer, ask, box, expect, test, unfold } from './run'

const side = (page: Page) => page.getByRole('navigation', { name: 'Main' })
/** The conversations on the page of the project, and in the sidebar. */
const threads = (page: Page) => page.getByRole('region', { name: 'Conversations', exact: true })
const tree = (page: Page) => side(page).getByRole('group', { name: 'Conversations in Video game' }).locator('.chat-link')
const toPage = (page: Page) => page.locator('.topbar-title').getByRole('button', { name: 'Video game' }).click()
const card = (page: Page) => answer(page).getByRole('region', { name: 'Needs your approval' })
const started = (page: Page) => page.getByRole('region', { name: 'Threads that were started' })
const back = (page: Page) => page.getByRole('group', { name: /threads? came back/ })
/** Who came back, once the line is opened. */
const names = (page: Page) => back(page).locator('header b')

/** How the pretend model names every conversation. */
const NAME = 'Softer water waves'

/** The words that let the pretend model share out these jobs. */
const give = (...jobs: [string, string][]) => `Use: start_threads ${JSON.stringify({ threads: jobs.map(([name, job]) => ({ name, job })) })}`

async function game(page: Page) {
  await side(page).getByRole('button', { name: 'Projects', exact: true }).click()
  await page.getByRole('button', { name: 'New project' }).first().click()
  await page.getByRole('dialog').getByLabel('Name').fill('Video game')
  await page.getByRole('dialog').getByRole('button', { name: 'Create' }).click()
  await expect(page.getByRole('heading', { name: 'Video game', level: 1 })).toBeVisible()
}

test('a conversation proposes threads, the person starts them, and their results come back', async ({ page, open }) => {
  await open('strata')
  await game(page)
  await ask(page, give(['Act one', 'Write this: The hero leaves home.'], ['Act two', 'slowly'], ['Music', 'Write this: Drums.']))
  await expect(card(page).getByRole('heading')).toHaveText('Start these 3 threads?')
  await expect(tree(page)).toHaveCount(1)
  await card(page).getByRole('button', { name: 'What Act one should do' }).click()
  await expect(card(page).getByText('Write this: The hero leaves home.')).toBeVisible()
  await card(page).getByRole('checkbox', { name: 'Include Music' }).uncheck()
  await card(page).getByRole('button', { name: 'Start 2 threads' }).click()
  await expect(tree(page)).toHaveText([/./, 'Act one', 'Act two'])
  await expect(started(page).getByRole('button', { name: /^Act/ })).toHaveCount(2)
  await expect(back(page)).toHaveText('2 threads came back', { timeout: 15_000 })
  await expect(answer(page)).toContainText('The hero leaves home.')
  // the row begins where the answers begin, and not further to the right
  const at = async (what: ReturnType<typeof back>) => (await what.boundingBox())!.x
  expect(Math.abs((await at(back(page))) - (await at(answer(page))))).toBeLessThan(1)

  await unfold(back(page))
  await expect(names(page)).toHaveText(['“Act one” gave its result to this conversation', '“Act two” gave its result to this conversation'])

  await expect(page.locator('.topbar-title')).toHaveText(`Video game${NAME}`)
  await toPage(page)
  await expect(page.getByRole('heading', { name: 'Video game', level: 1 })).toBeVisible()
  await expect(threads(page).getByRole('listitem')).toHaveText([/^Softer water waves/, 'Act oneDone', 'Act twoDone'])
  await threads(page).getByRole('button', { name: /^Act one/ }).click()
  await expect(page.locator('.topbar-title')).toHaveText('Video gameAct one')
  // its job was not said by the person, so it stays closed
  const job = page.getByRole('group', { name: 'Job from “Softer water waves”' })
  await expect(job).not.toContainText('Write this')
  await expect(await unfold(job)).toContainText('“Softer water waves” gave this conversation a job')
  await expect(job.locator('.bubble')).toHaveText('Write this: The hero leaves home.')
  await expect(answer(page)).toContainText('The hero leaves home.')

  // a project opens on its page, and folds in the list of chats
  await page.reload()
  await expect(tree(page)).toHaveCount(0)
  await side(page).getByRole('button', { name: 'Video game', exact: true }).click()
  await expect(threads(page).getByRole('listitem')).toHaveCount(3)
  await expect(tree(page)).toHaveCount(3)
  await side(page).getByRole('button', { name: 'Hide the conversations in Video game' }).click()
  await expect(tree(page)).toHaveCount(0)
  await side(page).getByRole('button', { name: 'Show the conversations in Video game' }).click()
  await tree(page).filter({ hasText: NAME }).click()
  await expect(back(page)).toHaveText('2 threads came back')
})

test('a thread shares out its own job, after a yes, and everything is one tree', async ({ page, open }) => {
  test.slow() // five answers, one after the other
  await open('strata')
  await game(page)
  await ask(page, give(['Act one', give(['The storm', 'Write this: Waves hit the tower.'], ['The letter', 'slowly'])], ['Act two', 'Write this: The end.']))
  await card(page).getByRole('button', { name: 'Start 2 threads' }).click()
  await expect(started(page).getByRole('button', { name: /^Act one/ })).toContainText('Needs you', { timeout: 15_000 })
  await started(page).getByRole('button', { name: /^Act one/ }).click()
  await expect(card(page).getByRole('heading')).toHaveText('Start these 2 threads?')
  await card(page).getByRole('button', { name: 'Start 2 threads' }).click()
  await expect(tree(page)).toHaveText([/./, 'Act one', 'The storm', 'The letter', 'Act two'])
  const left = async (name: string) => (await tree(page).filter({ hasText: name }).locator('span').first().boundingBox())!.x
  expect(await left('The storm')).toBeGreaterThan(await left('Act one'))
  await expect(back(page)).toBeVisible({ timeout: 15_000 })
  await unfold(back(page))
  await expect(names(page)).toHaveText([/^“The storm”/, /^“The letter”/])
  await expect(answer(page)).toContainText('Waves hit the tower.')
  await tree(page).filter({ hasText: 'The storm' }).click()
  await expect(page.locator('.topbar-title')).toHaveText('Video gameThe storm')
  await expect(page.locator('.question')).toContainText('Job from “Act one”')

  // the conversation at the top hears of it only through the thread it started
  await tree(page).first().click()
  await expect(back(page)).toBeVisible({ timeout: 20_000 })
  await unfold(back(page))
  await expect(names(page)).toHaveText([/^“Act one”/, /^“Act two”/])
  await toPage(page)
  await expect(threads(page).getByRole('listitem')).toHaveText([/^Softer water waves/, 'Act oneDone', 'The stormDone', 'The letterDone', 'Act twoDone'], { timeout: 15_000 })
})

test('threads are refused in the person’s words, and stopped and gone on with together', async ({ page, open }) => {
  await open('strata')
  await game(page)
  await ask(page, give(['Act one', 'slowly']))
  await expect(card(page)).toBeVisible()
  await box(page).fill('Two acts, please')
  await box(page).press('Enter')
  await expect(answer(page)).toContainText('They said: Two acts, please')
  await expect(tree(page)).toHaveCount(1)

  await ask(page, give(['Act one', 'slowly'], ['Act two', 'slowly']))
  await card(page).getByRole('button', { name: 'Start 2 threads' }).click()
  const lines = started(page).getByRole('button', { name: /^Act/ })
  await expect(lines.first()).toContainText('Working', { timeout: 15_000 })
  await started(page).getByRole('button', { name: 'Stop all' }).click()
  await expect(lines).toHaveText(['Act oneStopped', 'Act twoStopped'])
  await started(page).getByRole('button', { name: 'Go on' }).click()
  await expect(back(page)).toHaveText('2 threads came back', { timeout: 15_000 })
})

test('a branch goes its own way from any answer', async ({ page, open }) => {
  await open('strata')
  await ask(page, 'Write this: The first idea.')
  await expect(answer(page)).toContainText('The first idea.')
  await ask(page, 'Write this: The second idea.')
  await expect(answer(page)).toContainText('The second idea.')
  await expect(page.locator('.topbar-title')).toHaveText('Softer water waves')
  const first = page.getByRole('article').first()
  await first.hover()
  await first.getByRole('button', { name: 'Branch from here' }).click()
  await expect(page.getByRole('article')).toHaveCount(1)
  await expect(page.getByRole('note')).toContainText('Branched from Softer water waves.')
  await ask(page, 'Write this: Another idea.')
  await expect(page.getByRole('article')).toHaveCount(2)
  await expect(answer(page)).toContainText('Another idea.')
  await page.getByRole('note').getByRole('button').click()
  await expect(answer(page)).toContainText('The second idea.')
  await expect(page.getByRole('note')).toHaveCount(0)
})

test('every question on the page of a project begins a conversation, and all of them are equal', async ({ page, open }) => {
  await open('strata')
  await game(page)
  await expect(page.getByText('They can start threads for larger work, and ask and tell each other things.')).toBeVisible()
  await expect(box(page)).toHaveAttribute('placeholder', 'Start a new conversation')
  await ask(page, 'Write this: The first one.')
  await expect(answer(page)).toContainText('The first one.')
  await expect(page.locator('.topbar-title')).toHaveText(`Video game${NAME}`)
  await answer(page).hover()
  await answer(page).getByRole('button', { name: 'Branch from here' }).click()
  await expect(page.getByRole('note')).toBeVisible()
  await toPage(page)
  await expect(threads(page).getByRole('listitem')).toHaveCount(2)
  await expect(threads(page).getByRole('img', { name: 'Branch' })).toHaveCount(1)
  await expect(page.getByText('They can start threads for larger work')).toHaveCount(0)

  await box(page).fill('A second one')
  await side(page).getByRole('button', { name: 'New chat' }).click()
  await expect(box(page)).toHaveValue('')
  await side(page).getByRole('button', { name: 'Video game', exact: true }).click()
  await expect(box(page)).toHaveValue('A second one')
  await box(page).press('Enter')
  await expect(answer(page)).toContainText('A second one')
  await toPage(page)
  await expect(threads(page).getByRole('listitem')).toHaveCount(3)
  await expect(box(page)).toHaveValue('')
  // the first one is renamed, pinned and deleted like any other
  await threads(page).getByRole('button', { name: `Options for ${NAME}` }).last().click()
  for (const what of ['Rename', 'Pin', 'Move to a project', 'Archive', 'Delete']) await expect(page.getByRole('button', { name: what, exact: true })).toBeVisible()
  await page.getByRole('button', { name: 'Delete', exact: true }).click()
  await page.getByRole('dialog').getByRole('button', { name: 'Delete' }).click()
  await expect(threads(page).getByRole('listitem')).toHaveCount(2)
})

test('one conversation asks another one, and both show it', async ({ page, open }) => {
  await open('strata')
  await game(page)
  await ask(page, 'Write this: The hero has a red scarf.')
  await expect(page.locator('.topbar-title')).toHaveText(`Video game${NAME}`)
  await tree(page).first().dblclick()
  await side(page).getByRole('textbox', { name: 'Chat name' }).fill('Hero looks')
  await side(page).getByRole('textbox', { name: 'Chat name' }).press('Enter')
  await toPage(page)
  await ask(page, give(['Hero looks', 'Which colour is the scarf? Write this: It is red.']))
  await expect(back(page)).toHaveText('A thread came back', { timeout: 15_000 })
  await expect(answer(page)).toContainText('It is red.')
  await expect(page.locator('.topbar-title')).toHaveText(`Video game${NAME}`)
  await toPage(page)
  await expect(threads(page).getByRole('listitem')).toHaveCount(2)
  // it stands beside the one that asked, not below it
  const left = async (name: string) => (await threads(page).getByRole('listitem').filter({ hasText: name }).locator('span').first().boundingBox())!.x
  expect(await left('Hero looks')).toBe(await left(NAME))
  await threads(page).getByRole('button', { name: /^Hero looks/ }).first().click()
  const job = page.getByRole('group', { name: `Job from “${NAME}”` })
  await expect(await unfold(job)).toContainText(`“${NAME}” gave this conversation a job`)
})

test('one sidebar on the right, which stays closed and opens again as the person left it', async ({ page, open }) => {
  await open('strata')
  await game(page)
  await ask(page, 'hello')
  await expect(answer(page)).toContainText('You said: hello')
  const panel = page.getByRole('complementary')
  await expect(panel).toHaveCount(0)
  await page.getByRole('button', { name: 'Open side panel' }).click()
  await expect(panel).toHaveCount(1)
  await expect(panel.getByRole('heading', { name: 'Instructions' })).toBeVisible()
  await panel.getByRole('button', { name: 'This chat' }).click()
  await expect(panel.getByRole('heading', { name: 'Your questions' })).toBeVisible()
  await panel.getByRole('button', { name: 'Project', exact: true }).click()
  await page.reload()
  await side(page).getByRole('button', { name: 'Video game', exact: true }).click()
  await threads(page).getByRole('button', { name: /^Softer water waves/ }).click()
  await expect(panel.getByRole('heading', { name: 'Instructions' })).toBeVisible()
  await panel.getByRole('button', { name: 'Close the panel' }).click()
  await expect(panel).toHaveCount(0)
  await page.reload()
  await side(page).getByRole('button', { name: 'Video game', exact: true }).click()
  await threads(page).getByRole('button', { name: /^Softer water waves/ }).click()
  await expect(answer(page)).toBeVisible()
  await expect(panel).toHaveCount(0)

  // a creation opens it too, and it is the same one
  await ask(page, `Write this: \`\`\`html\n<!doctype html>\n<title>The map</title>\n${'<p>A path.</p>\n'.repeat(12)}\`\`\``)
  await expect(panel).toHaveCount(1)
  await expect(panel).toContainText('The map')
  await panel.getByRole('button', { name: 'Close the panel' }).click()
  await expect(panel).toHaveCount(0)
})
