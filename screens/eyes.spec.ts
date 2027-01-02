// Prometheus plays the games it makes before the answer ends, takes pictures, and has what is wrong repaired.
import { uses } from './boat'
import { answer, ask, expect, pickModel, test } from './run'
import type { Page } from 'playwright/test'

const steps = (page: Page) => answer(page).locator('.steps')
async function unfold(page: Page) {
  await expect(answer(page).locator('.under')).toBeVisible({ timeout: 60_000 })
  const line = answer(page).locator('.step-line')
  if ((await line.getAttribute('aria-expanded')) === 'false') await line.click()
}

/** A dungeon with its own rules, the way models write one. */
const dungeon = (hud: string, more = '') => `<!doctype html><html><head><title>Dungeon</title><style>
body { margin: 0; background: #14101c; color: #eee; font: 16px monospace; text-align: center; }
#hud { color: ${hud}; padding: 8px; }
canvas { background: #2a2036; }
</style></head><body><div id="hud">HP 10 · Gold 0 · Floor 1</div><canvas id="map" width="640" height="480"></canvas><div><button id="go">Enter the dungeon</button></div>
<script>
const pen = document.getElementById('map').getContext('2d')
let hero = { x: 5, y: 5 }, began = false
const rooms = [[2, 2, 8, 6], [12, 4, 6, 8]]
document.getElementById('go').onclick = (e) => { began = true; e.target.remove(); draw() }
addEventListener('keydown', (e) => {
  if (!began) return
  if (e.key === 'ArrowRight') hero.x++
  if (e.key === 'ArrowDown') hero.y++
  ${more}
  draw()
})
function draw() {
  pen.clearRect(0, 0, 640, 480)
  pen.fillStyle = '#6b5b7b'
  for (const [x, y, w, h] of rooms) pen.fillRect(x * 32, y * 32, w * 32, h * 32)
  pen.fillStyle = '#ffd43b'
  pen.fillRect(hero.x * 32, hero.y * 32, 28, 28)
}
</script></body></html>`

const written = (html: string) => `/check Write this: Here is your dungeon.\n\n\`\`\`html dungeon.html\n${html}\n\`\`\``

/** A game of cards, which has no drawing and no keys. */
const cards = (script: string) => `<!doctype html><html><head><title>Card Clash</title><style>
body { margin: 0; padding: 24px; background: #14182a; color: #eee; font: 16px sans-serif; text-align: center; }
button { padding: 24px 12px; margin: 6px; background: #2b3358; color: #fff; border: 1px solid #6b7bd0; border-radius: 8px; }
</style></head><body><h1>Card Clash</h1><p id="enemy"></p><p id="you"></p><div id="hand"></div><button id="end">End turn</button><div id="says"></div>
<script>
let enemy = 30, you = 40, energy = 3
const says = document.getElementById('says')
${script}
function show() {
  document.getElementById('enemy').textContent = 'Enemy HP ' + enemy
  document.getElementById('you').textContent = 'Your HP ' + you + ' · Energy ' + energy
  document.getElementById('hand').innerHTML = ''
  for (const name of ['Strike', 'Guard', 'Strike']) {
    const card = document.createElement('button')
    card.textContent = name
    card.onclick = () => { if (energy) { energy--; enemy -= 6; log('You play ' + name); show() } }
    document.getElementById('hand').append(card)
  }
}
document.getElementById('end').onclick = () => { energy = 3; you -= 5; log('The enemy hits you'); show() }
log('The fight begins')
show()
</script></body></html>`
const LOG = "function log(words) { says.textContent = words }"

test.describe('with a mistake in it', () => {
test.use({ broken: true })
test('a card game that does not start is repaired, also when the change comes without its first mark', async ({ page, open }) => {
  test.slow()
  await open('strata')
  const wrong = cards('')
  await ask(page, `/check Write this: Here is your card game.\n\n\`\`\`html cards.html\n${wrong}\n\`\`\`\nwhen told\nThe log was missing.\n\n\`\`\`html cards.html\nconst says = document.getElementById('says')\n=======\nconst says = document.getElementById('says')\n${LOG}\n>>>>>>> REPLACE\n\`\`\``)
  await unfold(page)
  await expect(steps(page)).toContainText('Played cards.html and found 1 problem')
  await expect(steps(page)).toContainText('Played cards.html, all fine')
  await steps(page).getByRole('button', { name: 'found 1 problem' }).click()
  await expect(steps(page)).toContainText('log is not defined')
  await expect(page.getByRole('complementary', { name: 'Side panel' })).toContainText('2 of 2')
  await expect(answer(page)).not.toContainText('REPLACE')
  if (process.env.SHOTS) await page.screenshot({ path: `${process.env.SHOTS}/cards.png` })
})
test('a game made in a chat is played, and what is wrong with it is repaired before the answer ends', async ({ page, open }) => {
  test.slow()
  await open('strata')
  const wrong = dungeon('#1c1826', 'if (e.key === \'ArrowDown\') monsters.move()')
  await ask(page, `${written(wrong)}\nwhen told\nThe monsters were missing, and nobody could read the line at the top.\n\n\`\`\`html dungeon.html\n<<<<<<< SEARCH\n#hud { color: #1c1826; padding: 8px; }\n=======\n#hud { color: #ffe066; padding: 8px; }\n>>>>>>> REPLACE\n\`\`\`\n\n\`\`\`html dungeon.html\n<<<<<<< SEARCH\n  if (e.key === 'ArrowDown') monsters.move()\n=======\n>>>>>>> REPLACE\n\`\`\``)
  await unfold(page)
  await expect(steps(page)).toContainText('Played dungeon.html and found 2 problems')
  await expect(steps(page)).toContainText('Played dungeon.html, all fine')
  await steps(page).getByRole('button', { name: 'found 2 problems' }).click()
  await expect(steps(page)).toContainText('monsters is not defined')
  await expect(steps(page)).toContainText('The words "HP 10 · Gold 0 · Floor 1" can\'t be read')
  await expect(steps(page).getByRole('img', { name: 'The game right after its start' })).toBeVisible()
  await expect(steps(page).getByRole('img', { name: 'The game after some seconds of playing' })).toBeVisible()
  // the first words stay a part of the answer
  await expect(answer(page)).toContainText('Here is your dungeon.')
  await expect(page.locator('.try-out')).toHaveCount(0)
  if (process.env.SHOTS) await page.screenshot({ path: `${process.env.SHOTS}/repaired.png` })
})
})

test('a game that begins right behind a sentence is there and played, and a change goes into it', async ({ page, open }) => {
  test.slow()
  await open('strata')
  await ask(page, `/check Write this: It works in one file: \`\`\`html\n${dungeon('#ffe066')}\n\`\`\``)
  await unfold(page)
  await expect(steps(page)).toContainText('Played Dungeon, all fine')
  await expect(answer(page)).toContainText('It works in one file:')
  await expect(answer(page)).not.toContainText('getContext')
  const panel = page.getByRole('complementary', { name: 'Side panel' })
  await expect(panel.frameLocator('iframe').getByRole('button', { name: 'Enter the dungeon' })).toBeVisible()
  await ask(page, '/check Write this: The line is green now.\n\n```html\n<<<<<<< SEARCH\n#hud { color: #ffe066; padding: 8px; }\n=======\n#hud { color: #8ce99a; padding: 8px; }\n>>>>>>> REPLACE\n```')
  await expect(panel).toContainText('2 of 2', { timeout: 60_000 })
  await expect(panel.frameLocator('iframe').locator('#hud')).toHaveCSS('color', 'rgb(140, 233, 154)')
})

test('a model that can judge pictures looks at a game that runs well, and a plain page is left alone', async ({ page, open }) => {
  test.slow()
  await open('strata')
  await pickModel(page, 'Gemma')
  await ask(page, written(dungeon('#ffe066')))
  await unfold(page)
  await expect(steps(page)).toContainText('Played dungeon.html, all fine')
  await expect(steps(page)).toContainText('Looked at the pictures, nothing looks wrong')
  await steps(page).getByRole('button', { name: 'Played dungeon.html' }).click()
  const start = steps(page).getByRole('img', { name: 'The game right after its start' }), later = steps(page).getByRole('img', { name: 'The game after some seconds of playing' })
  await expect(start).toBeVisible()
  // the hero has moved
  expect(await start.getAttribute('src')).not.toBe(await later.getAttribute('src'))
  if (process.env.SHOTS) await page.screenshot({ path: `${process.env.SHOTS}/looked.png` })

  await ask(page, '/check Write this: Here is your page.\n\n```html card.html\n<h1>Happy birthday</h1>\n<button>Open</button>\n```')
  await expect(answer(page).locator('.under')).toBeVisible({ timeout: 60_000 })
  await expect(answer(page)).toContainText('Here is your page.')
  await expect(answer(page).locator('.steps')).toHaveCount(0)
})

test('a game among the files of a project is played when a part of it was changed', async ({ page, open }) => {
  test.slow()
  await open('strata')
  await page.getByRole('navigation', { name: 'Main' }).getByRole('button', { name: 'Projects', exact: true }).click()
  await page.getByRole('button', { name: 'New project' }).first().click()
  await page.getByRole('dialog').getByLabel('Name').fill('Tiny RPG')
  await page.getByRole('dialog').getByRole('button', { name: 'Create' }).click()
  const [before, code, after] = dungeon('#ffe066').split(/<script>|<\/script>/)
  await page.locator('aside input[type=file]').setInputFiles([['dungeon.html', `${before}<script src="game.js"></script>${after}`], ['game.js', code!], ['notes.txt', 'Ask Ada.']]
    .map(([name, words]) => ({ name: name!, mimeType: 'text/plain', buffer: Buffer.from(words!) })))
  await expect(page.getByRole('complementary', { name: 'About this project' }).getByRole('listitem')).toHaveCount(3)

  await ask(page, '/check ' + uses(['change_project_file', { name: 'notes.txt', text: 'Ask Bo.' }]))
  await unfold(page)
  await expect(steps(page)).not.toContainText('Played')
  const turns = page.getByRole('article')
  const turnCount = await turns.count()
  await ask(page, '/check ' + uses(['change_project_file', { name: 'game.js', old_text: '#ffd43b', new_text: '#51cf66' }]))
  await expect(turns).toHaveCount(turnCount + 1)
  await expect(answer(page).locator('.under')).toBeVisible({ timeout: 60_000 })
  const status = answer(page).locator('.step-line')
  const changed = steps(page).getByText('Changed game.js', { exact: true })
  // Completed history is absent until the main status is opened.
  await expect(status).toHaveAttribute('aria-expanded', 'false')
  await expect(changed).toHaveCount(0)
  await status.press('Enter')
  await expect(changed).toBeVisible()
  await expect(steps(page)).toContainText('Played dungeon.html, all fine')
  await expect(steps(page)).toHaveText(/Changed game\.js[\s\S]*Played dungeon\.html, all fine/)
})

test('a change to a game that did not fit is written again, and the one after it goes in', async ({ page, open }) => {
  test.slow()
  await open('strata')
  await ask(page, written(dungeon('#ffe066')))
  await unfold(page)
  const swap = (from: string, to: string) => `\`\`\`html dungeon.html\n<<<<<<< SEARCH\n${from}\n=======\n${to}\n>>>>>>> REPLACE\n\`\`\``
  await ask(page, `/check Write this: The hero is green now.\n\n${swap("  pen.fillStyle = 'gold'", "  pen.fillStyle = 'green'")}\nwhen told\nNow it is in.\n\n${swap("  pen.fillStyle = '#ffd43b'", "  pen.fillStyle = '#51cf66'")}`)
  await expect(answer(page)).toContainText('Now it is in.', { timeout: 30_000 })
  await unfold(page)
  await steps(page).getByRole('button', { name: 'The change to dungeon.html didn’t fit' }).click()
  await expect(steps(page)).toContainText('Prometheus asked the model to write the change again.')
  await expect(steps(page)).toContainText('Played dungeon.html, all fine')
  await expect(page.getByRole('complementary', { name: 'Side panel' })).toContainText('2 of 2')
})
