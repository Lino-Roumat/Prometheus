// A game or an app that is built in a plain chat, in a folder that Prometheus makes for it.

import type { Page } from 'playwright/test'
import { answer, ask, expect, test } from './run'

const panel = (page: Page) => page.getByRole('complementary', { name: 'Side panel' })
const inside = (page: Page) => panel(page).frameLocator('iframe')
const way = (page: Page, name: 'Preview' | 'Code') => panel(page).getByRole('button', { name, exact: true })
const done = (page: Page) => expect(answer(page).getByRole('button', { name: 'Copy answer' })).toBeVisible({ timeout: 20_000 })
const use = (tool: string, inputs: object) => `${tool} ${JSON.stringify(inputs)}`

const CARDS = ['Ember', 'Frost', 'Gale', 'Stone', 'Tide', 'Thorn', 'Spark', 'Mist', 'Dune', 'Moss', 'Coal', 'Rain']
const PAGE = `<!DOCTYPE html>
<html lang="en">
<head>
<title>Dragon cards</title>
<style>body { background: #14202b; color: #fff; font: 18px system-ui }</style>
</head>
<body>
<h1>Your dragons</h1>
${CARDS.map((c) => `<button class="card">${c} dragon</button>`).join('\n')}
<p id="said"></p>
<script src="game.js"></script>
</body>
</html>
`

test('a game is watched while it is written into its folder, played, changed and taken back', async ({ page, open }) => {
  test.setTimeout(60_000)
  await open('strata,wide')
  await ask(page, `Make me a card game with dragons. Use: start_building {"name":"Card game"} then ${use('write_file', { path: 'game.js', text: "document.getElementById('said').textContent = 'Three cards for you'" })} then slow ${use('write_file', { path: 'index.html', text: PAGE })}`)
  await expect(panel(page)).toContainText(/Writing line \d+/)
  await expect(way(page, 'Code')).toHaveAttribute('aria-pressed', 'true')
  await done(page)
  await expect(way(page, 'Preview')).toHaveAttribute('aria-pressed', 'true')
  await expect(inside(page).getByText('Three cards for you')).toBeVisible()
  // one card for the page, and the files with the way back below it
  await expect(answer(page).getByRole('button', { name: 'Dragon cards App' })).toBeVisible()
  await expect(answer(page).getByRole('region', { name: 'What changed' })).toContainText('game.js')

  await ask(page, `Call them my dragons. Use: ${use('edit_file', { path: 'index.html', old_text: 'Your dragons', new_text: 'My dragons' })}`)
  await done(page)
  await expect(inside(page).getByRole('heading', { name: 'My dragons' })).toBeVisible()
  await expect(answer(page).getByRole('button', { name: 'Dragon cards App, version 2 of 2' })).toBeVisible()
  await answer(page).getByRole('button', { name: 'Undo all changes' }).click()
  await expect(inside(page).getByRole('heading', { name: 'Your dragons' })).toBeVisible()

  // the folder is one click away, and in Crafts it is one thing
  await panel(page).getByRole('button', { name: 'Show everything in this chat' }).click()
  await expect(panel(page).getByRole('region', { name: 'Files on your PC' }).getByRole('button', { name: /Open the folder.*Card game/ })).toBeVisible()
  await expect(panel(page).getByRole('region', { name: 'Written here' }).getByRole('button')).toHaveCount(1)
  await page.getByRole('button', { name: 'Crafts' }).click()
  await expect(page.getByRole('button', { name: /^Dragon cards/ })).toHaveCount(1)
  await expect(page.getByText('game.js')).toHaveCount(0)
})

test('deleting the chat says that the files stay', async ({ page, open }) => {
  await open('strata,wide')
  await ask(page, `Build me a budget app. Use: start_building {"name":"Budget app"} then ${use('write_file', { path: 'index.html', text: '<!doctype html><title>Budget</title><h1>Budget</h1>' })}`)
  await done(page)
  const row = page.getByRole('navigation', { name: 'Main' }).locator('.chat-row, li').filter({ hasText: /budget|waves/i }).first()
  await row.hover()
  await row.getByRole('button', { name: /^Options for/ }).click()
  await page.getByRole('button', { name: 'Delete', exact: true }).click()
  await expect(page.getByRole('dialog')).toContainText(/The files stay on your PC, in .*Budget app/)
})
