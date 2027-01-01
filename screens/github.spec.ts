import { boat, card, connect, dialog, section, uses } from './boat'
import { answer, ask, expect, test } from './run'

test('GitHub is connected in Settings with a code, and disconnected again', async ({ page, open, context }) => {
  await context.grantPermissions(['clipboard-read', 'clipboard-write'])
  await open('strata,github')
  await page.getByRole('button', { name: 'Settings' }).click()
  const row = page.getByRole('group', { name: 'GitHub' })
  // closing the window with the code stops the waiting, and a new one can be asked for
  await row.getByRole('button', { name: 'Connect' }).click()
  await dialog(page).getByRole('button', { name: 'Cancel' }).click()
  await expect(dialog(page)).toHaveCount(0)
  await row.getByRole('button', { name: 'Connect' }).click()
  await connect(page)
  expect(await page.evaluate(() => navigator.clipboard.readText())).toBe('WDJB-MJHT')
  await expect(row).toContainText('Connected as lino.')
  await row.getByRole('button', { name: 'Repositories' }).click()
  await expect(dialog(page).getByRole('listitem')).toHaveCount(2)
  await page.keyboard.press('Escape')
  await row.getByRole('button', { name: 'Disconnect' }).click()
  await dialog(page).getByRole('button', { name: 'Disconnect' }).click()
  await expect(row.getByRole('button', { name: 'Connect' })).toBeVisible()
  await expect(page.getByRole('alert')).toHaveCount(0)
})

test('a project works on a repository, and the person decides what is sent', async ({ page, open }) => {
  test.slow() // three answers and a download
  const address = await open('strata,github')
  await boat(page)
  await expect(page.locator('.folder-path')).toContainText('boat')
  await expect(section(page).getByText('Nothing waiting to be sent')).toBeVisible()
  await section(page).getByRole('button', { name: 'Get the latest' }).click()
  await expect(section(page).getByText('Already the latest')).toBeVisible()

  await ask(page, uses(
    ['read_github', { number: 3 }],
    ['read_github', { number: 7, part: 'checks' }],
    ['write_file', { path: 'src/flag.js', text: 'export const colour = "blue"\n' }],
    ['open_pull_request', { title: 'Raise a flag', about: 'A blue flag.\n\nChecked by hand.' }],
  ))
  await expect(card(page).getByRole('heading')).toHaveText('Open a pull request?', { timeout: 15_000 })
  await expect(card(page).getByText('lino/boat, private')).toBeVisible()
  await expect(card(page).getByText('Checked by hand.')).toBeVisible()
  await card(page).getByRole('button', { name: /flag\.js/ }).click()
  await expect(card(page).locator('.diff .added')).toHaveText('+export const colour = "blue"\n')
  await card(page).getByRole('button', { name: 'Send to GitHub' }).click()

  const sent = answer(page).getByRole('region', { name: 'Sent to GitHub' })
  await expect(sent).toContainText('Pull request #9Raise a flag', { timeout: 15_000 })
  const work = answer(page).getByRole('region', { name: 'Repository work' })
  await expect(work).toHaveCount(0)
  await answer(page).getByRole('button', { name: /Worked for/ }).click()
  const summary = answer(page).getByRole('button', { name: /^Repository work/ })
  await summary.click()
  await expect(work).toContainText('GitHub confirmed pull request #9')
  await expect(work).toContainText('2 test runs, 1 failed')
  await expect(answer(page).getByRole('region', { name: 'What changed' })).toContainText('src/flag.js')
  const steps = answer(page).locator('.steps')
  await expect(steps.getByText('Read issue #3')).toBeVisible()
  await steps.getByRole('button', { name: 'Looked at the tests of pull request #7' }).click()
  await expect(steps.getByText('A taller mast: 2 test runs, 1 failed')).toBeVisible()
  await expect(steps.getByText('Opened pull request #9')).toBeVisible()
  await sent.getByRole('button', { name: 'Open on GitHub' }).click()
  await expect.poll(async () => JSON.stringify(await (await page.request.get(`${address}/api/shell/x`)).json())).toContain('https://github.com/lino/boat/pull/9')

  // the next change goes to the same pull request, and this time the person says no
  await ask(page, uses(['edit_file', { path: 'src/flag.js', old_text: 'blue', new_text: 'red' }], ['open_pull_request', { title: 'A red flag', about: '' }], ['comment_on_github', { number: 9, text: 'It is red now.' }]))
  await expect(card(page).getByRole('heading')).toHaveText('Add to pull request #9?', { timeout: 15_000 })
  await card(page).getByRole('button', { name: 'Don’t send' }).click()
  await expect(card(page).getByRole('heading')).toHaveText('Comment on pull request #9?')
  await card(page).getByRole('button', { name: 'Send to GitHub' }).click()
  await expect(answer(page).getByRole('region', { name: 'Sent to GitHub' })).toContainText('Comment on pull request #9', { timeout: 15_000 })

  await expect(answer(page).locator('.under')).toBeVisible()
  await expect(work).toHaveCount(0)
  await answer(page).getByRole('button', { name: /Worked for/ }).click()
  await summary.click()
  await expect(work).toContainText('You declined the send')
  await expect(work).not.toContainText('GitHub confirmed')
  await expect(answer(page).locator('.repo-response')).toHaveCount(1)
  await expect(answer(page).locator('.repo-response')).not.toHaveAttribute('open', '')
  await page.locator('.topbar-title').getByRole('button', { name: 'My boat' }).click()
  await expect(section(page).getByText('On pull request #9, Raise a flag')).toBeVisible()
  await expect(section(page).getByText('1 changed file not on GitHub yet')).toBeVisible()
  await section(page).getByRole('button', { name: 'Options for the repository' }).click()
  await section(page).getByRole('button', { name: 'Stop using it here' }).click()
  await expect(section(page).getByText('The folder of this project is a copy of lino/boat.')).toBeVisible()
  await section(page).getByRole('button', { name: 'Use it here' }).click()
  await expect(section(page).getByRole('button', { name: 'Get the latest' })).toBeVisible()
})

test('checking an interrupted push shows remote and local evidence and can be dismissed', async ({ page, open }) => {
  await open('strata,github')
  const pending = { branch: 'prometheus/review', tip: 'a'.repeat(40) }
  let resolved = false
  await page.route('**/api/call/repo_state', route => route.fulfill({ json: { branch: 'main', pending: resolved ? undefined : pending } }))
  await page.route('**/api/call/inspect_push', route => route.fulfill({ json: {
    attempt: pending, state: 'missing', other: ['renamed'], local: { changed: 1, unsent: 0 }, paths: ['notes.md'],
    pull: { number: 9, state: 'closed', branch: 'renamed', contains: true, url: 'https://github.com/lino/boat/pull/9' },
  } }))
  await page.route('**/api/call/resolve_push', route => {
    resolved = true
    return route.fulfill({ json: {} })
  })
  await boat(page)
  const panel = section(page)
  const check = panel.getByRole('button', { name: 'Check GitHub' })
  await check.click()
  await expect(panel).toContainText('#9 · Closed · renamed')
  await panel.getByText(/Local edits \(up to/).click()
  await expect(panel.getByText('notes.md')).toBeVisible()
  await panel.getByRole('button', { name: 'Close', exact: true }).click()
  expect(resolved).toBe(false)
  await check.click()
  await panel.getByRole('button', { name: 'End this check' }).click()
  await expect(check).toHaveCount(0)
})
