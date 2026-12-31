import { answer, ask, expect, test } from './run'

test('a manual backup opens in a clean profile and can be tested again without changing the chat', async ({ page, open }) => {
  await open('ollama')
  await ask(page, 'Keep these words safe')
  await expect(answer(page)).toContainText(/\w/)
  const button = (name: string) => page.getByRole('button', { name, exact: true })
  await button('Settings').click()
  await expect(page.getByRole('region', { name: 'About' })).toContainText('This build is unsigned')
  await expect(page.getByText(/Newest file dated .*Daily copy checked for/)).toBeVisible()
  await button('Manage backups').click()
  const dialog = page.getByRole('dialog', { name: 'Backup and recovery' })
  await expect(dialog).toContainText('Back up linked folders')
  await expect(dialog).toContainText('Backups are unencrypted and may include desktop drafts and unsent attachments')
  await button('Back up now').click()
  await expect(dialog.getByRole('status')).toHaveText('Backup saved and tested')
  await expect(dialog).toContainText('1 chat · 2 messages')
  const copy = await dialog.getByRole('combobox').inputValue()
  expect(copy).toMatch(/^prometheus-.*-manual\.db$/)
  await dialog.getByRole('button', { name: 'Close', exact: true }).click()
  await button('Manage backups').click()
  await dialog.getByRole('combobox').selectOption(copy)
  await button('Test recovery').click()
  await expect(dialog.getByRole('status')).toHaveText('Database recovery passed')
  await expect(dialog).toContainText('1 chat · 2 messages')
  await page.route('**/api/shell/check_copy', (route) => route.fulfill({ status: 400, json: { code: 'damaged' } }))
  await button('Test recovery').click()
  await expect(dialog.getByRole('alert')).toContainText('This copy is damaged')
  await expect(dialog.getByRole('status')).toHaveCount(0)
  await dialog.getByRole('button', { name: 'Close', exact: true }).click()
  await button('Softer water waves').click()
  await expect(page.getByText('Keep these words safe', { exact: true })).toBeVisible()
})

test('the recovery preview distinguishes stored text and unavailable originals', async ({ page, open }) => {
  await open('ollama')
  await page.setViewportSize({ width: 860, height: 560 })
  const copy = { name: 'prometheus-2026-03-16.db', kind: 'daily', bytes: 90000 }
  await page.route('**/api/shell/saved_copies', (route) => route.fulfill({ json: [copy] }))
  await page.route('**/api/shell/check_copy', (route) => route.fulfill({ json: {
    copy, chats: 3, messages: 11, projects: 1, files: 1, versions: 0, saved: 1, omitted: 2,
    included: [{ name: 'map.zip', owner: 'Boat', versions: 0, extracted: true }],
    outside: [{ name: 'map.zip', owner: 'Boat', status: 'missing', kind: 'zip' }],
  } }))
  await page.getByRole('button', { name: 'Settings', exact: true }).click()
  await page.getByRole('button', { name: 'Manage backups' }).click()
  await page.getByRole('button', { name: 'Test recovery' }).click()
  const report = page.getByRole('region', { name: 'Database recovery passed' })
  await expect(report).toContainText('1 external item missing')
  await expect(report).toContainText('left out 2 messages')
  await expect(report.getByText('Original ZIP · Boat / map.zip')).toBeVisible()
  await report.getByText('1 project file in this copy').click()
  await expect(report.getByText('Extracted content only')).toBeVisible()
  await expect(page.getByRole('dialog')).toBeInViewport({ ratio: 0.99 })
})

test('a second folder gets verified copies and can be turned off without losing local backups', async ({ page, open }) => {
  await open('ollama')
  const button = (name: string) => page.getByRole('button', { name, exact: true })
  await button('Settings').click()
  await expect(page.getByText(/Daily copy checked for/)).toBeVisible()
  await button('Manage backups').click()
  const second = page.getByRole('region', { name: 'Second backup folder' })
  await expect(second).toContainText('unencrypted copies can include drafts and their attachments')
  await button('Choose folder').click()
  await expect(second).toContainText('Last successful external backup')
  await expect(second).toContainText('Prometheus-')
  await button('Back up now').click()
  await expect(second).toContainText('-manual.db')
  await button('Test last external backup').click()
  await expect(second.getByRole('status')).toHaveText('Database recovery passed')
  await button('Stop copying').click()
  await expect(button('Choose folder')).toBeVisible()
  await expect(second).not.toContainText('Last successful')
  await button('Test recovery').click()
  await expect(page.getByRole('dialog', { name: 'Backup and recovery' }).getByRole('status')).toHaveText('Database recovery passed')
})

test('an open recovery panel notices a missed manual copy and retries its original name', async ({ page, open }) => {
  await open('ollama')
  const name = 'prometheus-2026-03-16T1773651000000-manual.db'
  const status = { folder: 'Drive/Prometheus-original', failed: false, busy: false, missed: [] as string[] }
  await page.route('**/api/shell/second_status', (route) => route.fulfill({ json: status }))
  await page.route('**/api/shell/retry_second', (route) => {
    expect(route.request().postDataJSON().name).toBe(name)
    status.missed = []
    status.failed = false
    return route.fulfill({ json: status })
  })
  await page.getByRole('button', { name: 'Settings', exact: true }).click()
  await page.getByRole('button', { name: 'Manage backups' }).click()
  const second = page.getByRole('region', { name: 'Second backup folder' })
  await expect(second).toContainText(status.folder)
  status.failed = true
  status.missed = [name]
  await expect(second).toContainText(name)
  await second.getByRole('button', { name: 'Retry copy' }).click()
  await expect(second).not.toContainText(name)
})

test('a chosen backup is asked about first, and keeps what is there now', async ({ page, open }) => {
  await open('ollama')
  await ask(page, 'Keep these words safe')
  await expect(answer(page)).toContainText(/\w/)
  const button = (name: string) => page.getByRole('button', { name, exact: true })
  await button('Settings').click()
  await button('Manage backups').click()
  const dialog = page.getByRole('dialog', { name: 'Backup and recovery' })
  await button('Back up now').click()
  await expect(dialog.getByRole('status')).toHaveText('Backup saved and tested')
  const copy = await dialog.getByRole('combobox').inputValue()
  const asked = page.getByRole('dialog', { name: /^Go back to the backup of/ })
  const sent: string[] = []
  page.on('request', (r) => { if (r.url().endsWith('/api/shell/use_copy')) sent.push(r.postDataJSON().selected) })

  await dialog.getByRole('button', { name: 'Use this backup' }).click()
  await expect(asked).toContainText('What you have now is saved as a backup first')
  await asked.getByRole('button', { name: 'Cancel' }).click()
  await expect(asked).toHaveCount(0)
  expect(sent).toEqual([])

  // a backup that is no good changes nothing
  await page.route('**/api/shell/use_copy', (route) => route.fulfill({ status: 400, json: { code: 'damaged' } }), { times: 1 })
  await dialog.getByRole('button', { name: 'Use this backup' }).click()
  await asked.getByRole('button', { name: 'Use this backup' }).click()
  await expect(dialog.getByRole('alert')).toHaveText('Could not go back. Nothing was changed. This copy is damaged or incomplete. Try another backup.')

  // the real core accepts it, and the installed app would close now
  await dialog.getByRole('button', { name: 'Use this backup' }).click()
  await asked.getByRole('button', { name: 'Use this backup' }).click()
  await expect(dialog.getByRole('status')).toHaveText('Restarting with this backup…')
  await expect(dialog.getByRole('button', { name: 'Use this backup' })).toBeDisabled()
  expect(sent).toEqual([copy, copy])
})

test('after going back the start says so, and what was there before is first in the list', async ({ page, open }) => {
  await page.route('**/api/call/start', async (route) => {
    const response = await route.fetch()
    await route.fulfill({ response, json: { ...await response.json(), notice: { code: 'went_back', detail: 'prometheus-2026-03-16.db' } } })
  })
  await open('ollama')
  await expect(page.getByRole('alert')).toContainText('Prometheus went back to the backup of Mar 16, 2026.')
  await page.route('**/api/shell/saved_copies', (route) => route.fulfill({ json: [
    { name: 'prometheus-2026-03-20T1774000000000-back.db', kind: 'back', bytes: 90000 }, { name: 'prometheus-2026-03-16.db', kind: 'daily', bytes: 90000 },
  ] }))
  await page.getByRole('button', { name: 'Settings', exact: true }).click()
  await page.getByRole('button', { name: 'Manage backups' }).click()
  await expect(page.getByRole('combobox', { name: 'Saved backup' }).locator('option').first()).toHaveText(/^Before going back · Mar \d+, 2026/)
})
