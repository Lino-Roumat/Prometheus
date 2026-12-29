// A page is watched while a model writes it: its code word by word, or what is ready of it.

import type { Page } from 'playwright/test'
import { DIAGRAM, GAME, swap } from './made'
import { back, expect as expectPhone, say, test as onPhone } from './phones'
import { answer, ask, expect, test } from './run'

const panel = (page: Page) => page.getByRole('complementary', { name: 'Side panel' })
const inside = (page: Page) => panel(page).frameLocator('iframe')
const way = (page: Page, name: 'Preview' | 'Code') => panel(page).getByRole('button', { name, exact: true })
const code = (page: Page) => panel(page).locator('.panel-code')
const done = (page: Page) => expect(answer(page).getByRole('button', { name: 'Copy answer' })).toBeVisible({ timeout: 15_000 })

const DAYS = ['Monday', 'Tuesday', 'Wednesday', 'Thursday', 'Friday', 'Saturday', 'Sunday']
/** Its first script counts on what is only written at the end, and `more` makes the last one long. */
const tides = (more = 0) => `Here it is.

\`\`\`html
<!doctype html>
<html lang="en">
<head>
<title>Tide table</title>
<script src="https://cdn.tailwindcss.com"></script>
<script>addEventListener('DOMContentLoaded', () => { document.getElementById('out').textContent = 'Ready' })</script>
<style>body { background: rgb(238, 246, 248) }</style>
</head>
<body class="p-8">
<h1 class="text-3xl" onclick="missing()">Tides this week</h1>
${DAYS.map((day, n) => `<section class="rounded-xl bg-white p-5">\n<h2>${day}</h2>\n<p>High water at ${6 + n}:20 and low water at ${12 + n}:45 in the old harbour</p>\n</section>`).join('\n')}
<p id="out"></p>
<script>
${'// a line of the program\n'.repeat(more)}document.title = 'Done'
</script>
</body>
</html>
\`\`\`
`

test('the code is written before the eyes, and then the page opens', async ({ page, open }) => {
  await open('strata')
  await ask(page, `slowly Write this:\n${tides()}`)
  await expect(way(page, 'Code')).toHaveAttribute('aria-pressed', 'true')
  await expect(panel(page)).toContainText(/Writing line 1\d/)
  await expect(code(page)).toContainText('Tides this week')
  // the last line stays in view
  await expect.poll(() => code(page).evaluate((b) => b.scrollHeight - b.scrollTop - b.clientHeight)).toBeLessThan(60)
  await done(page)
  await expect(way(page, 'Preview')).toHaveAttribute('aria-pressed', 'true')
  await expect(inside(page).getByText('Ready')).toBeVisible()
  await way(page, 'Code').click()
  await expect(code(page)).toContainText("document.title = 'Done'")
  await expect(panel(page)).not.toContainText('Writing line')
})

test('what is ready is drawn, and a half of it never shows a mistake', async ({ page, open }) => {
  test.setTimeout(40_000)
  await open('strata')
  await ask(page, `slowly Write this:\n${tides(20)}`)
  await way(page, 'Preview').click()
  await expect(inside(page).getByRole('heading', { name: 'Tides this week' })).toBeVisible()
  await expect(panel(page)).toContainText('It works once it is finished.')
  // the same page goes on, instead of being opened again for every part
  await inside(page).locator('body').evaluate((b) => { b.ownerDocument.defaultView!.name = 'the same' })
  await inside(page).getByRole('heading', { name: 'Tides this week' }).click()
  await expect(inside(page).getByText('Sunday')).toBeVisible({ timeout: 15_000 })
  expect(await inside(page).locator('body').evaluate((b) => b.ownerDocument.defaultView!.name)).toBe('the same')
  await expect(inside(page).locator('section').first()).toHaveCSS('padding', '20px')
  await expect(inside(page).locator('body')).toHaveCSS('background-color', 'rgb(238, 246, 248)')
  await expect(inside(page).getByText('Ready')).toHaveCount(0)
  await expect(panel(page)).not.toContainText('doesn’t work')
  await page.getByRole('button', { name: 'Stop' }).click()
  // a page that was stopped stays as it was drawn
  await expect(panel(page)).toContainText('this may be incomplete')
  await expect(inside(page).getByText('Sunday')).toBeVisible()
  await expect(inside(page).getByText('Ready')).toHaveCount(0)
  await expect(panel(page)).not.toContainText('doesn’t work')
})

test('a game goes on behind its code', async ({ page, open }) => {
  await open('strata')
  await ask(page, `Write this:\n${GAME}`)
  await done(page)
  await inside(page).getByRole('button', { name: 'Climb' }).click()
  await expect(inside(page).getByText('Steps: 1')).toBeVisible()
  await inside(page).locator('body').evaluate((b) => { b.dataset.same = 'yes' })
  await way(page, 'Code').click()
  await expect(code(page)).toContainText('Climb')
  await expect(panel(page).locator('iframe')).toBeHidden()
  await way(page, 'Preview').click()
  await expect(inside(page).locator('body')).toHaveAttribute('data-same', 'yes')
  await expect(inside(page).getByText('Steps: 1')).toBeVisible()
})

test('a change is seen in its place while it is written', async ({ page, open }) => {
  await open('strata')
  await ask(page, `Write this:\n${GAME}`)
  await done(page)
  await way(page, 'Code').click()
  const line = '\n<p>Another line of the story.</p>'
  await ask(page, `slowly Write this:\n${swap('The Lighthouse', ['<h1>The Lighthouse</h1>', `<h1>The Last Light</h1>${line.repeat(12)}`])}`)
  await expect(panel(page)).toContainText(/Changing line \d+/)
  await expect(code(page)).toContainText('The Last Light')
  await expect(code(page).locator('.new-lines')).toBeInViewport()
  // the page itself waits for all of it
  await way(page, 'Preview').click()
  await expect(inside(page).getByRole('heading', { name: 'The Lighthouse' })).toBeVisible()
  await way(page, 'Code').click()
  await done(page)
  await expect(code(page).locator('.new-lines')).toHaveCount(0)
  await expect(way(page, 'Code')).toHaveAttribute('aria-pressed', 'true')
  await way(page, 'Preview').click()
  await expect(inside(page).getByRole('heading', { name: 'The Last Light' })).toBeVisible()
})

test('lines of the code can be pointed at, and a diagram has its words', async ({ page, open }) => {
  await open('strata')
  await ask(page, `Write this:\n${DIAGRAM}`)
  await done(page)
  await expect(inside(page).locator('svg .node')).toHaveCount(4)
  await way(page, 'Code').click()
  await panel(page).getByRole('button', { name: 'Change something in it' }).click()
  await expect(panel(page).getByRole('textbox', { name: 'What should change' })).toHaveAttribute('placeholder', 'Select what should change, or just say it')
  await code(page).locator('code').selectText()
  await expect(panel(page).locator('.change-bar .chip')).toHaveCount(1)
  // what is pointed at there means nothing in the page
  await way(page, 'Preview').click()
  await expect(panel(page).locator('.change-bar')).toHaveCount(0)
})

onPhone('a phone shows both too', async ({ add }) => {
  onPhone.setTimeout(40_000)
  const { phone } = await add('strata')
  await say(phone, `slowly Write this:\n${tides(20)}`)
  await answer(phone).getByRole('button', { name: /^Tide table/ }).tap()
  await expectPhone(panel(phone)).toContainText(/Writing line \d+/)
  await way(phone, 'Preview').tap()
  await expectPhone(inside(phone).getByRole('heading', { name: 'Tides this week' })).toBeVisible()
  await expectPhone(inside(phone).getByText('Tuesday')).toBeVisible()
  await expectPhone(inside(phone).getByText('Ready')).toHaveCount(0)
  await expectPhone(panel(phone)).not.toContainText('doesn’t work')
  await expectPhone(inside(phone).getByText('Ready')).toBeVisible({ timeout: 25_000 })
  await way(phone, 'Code').tap()
  await expectPhone(code(phone)).toContainText('Tides this week')
  await back(phone)
  await expectPhone(panel(phone)).toHaveCount(0)
})
