// The coding agent tries out the pages it makes, and shows the steps of a big job.
import { folder, uses } from './boat'
import { answer, ask, expect, test } from './run'
import type { Page } from 'playwright/test'

const steps = (page: Page) => answer(page).locator('.steps')
/** The steps fold away once an answer is done. */
async function unfold(page: Page) {
  await expect(answer(page).locator('.under')).toBeVisible({ timeout: 40_000 })
  const line = answer(page).locator('.step-line')
  if ((await line.getAttribute('aria-expanded')) === 'false') await line.click()
}

const GAME = `<!doctype html><title>Row</title><link rel="stylesheet" href="css/look.css"><canvas id="sea" width="90" height="30" style="width:600px"></canvas><p id="score">Score: 0</p><button id="start">Start</button><script src="js/row.js"></script>`
/** Without a plus between spaces, which the pretend model takes for two tools at once. */
const ROW = `let score = 0
const pen = document.getElementById('sea').getContext('2d')
let going = false, x = 0
document.getElementById('start').onclick = () => { going = true }
addEventListener('keydown', (e) => { if (going && e.key === 'ArrowRight') document.getElementById('score').textContent = 'Score: '.concat(++score) })
function draw() { pen.clearRect(0, 0, 90, 30); if (going) x = (x - -1) % 80; pen.fillRect(x, 5, 10, 10); requestAnimationFrame(draw) }
draw()`

test('a game is tried out with the files beside it, and played with a script', async ({ page, open }) => {
  await open('strata')
  await folder(page)
  await ask(page, uses(
    ['write_file', { path: 'my game/js/row.js', text: ROW }],
    ['write_file', { path: 'my game/css/look.css', text: 'p { color: teal }' }],
    ['write_file', { path: 'my game/index.html', text: GAME }],
    ['try_page', { page: 'my game/index.html' }],
    ['try_page', { page: 'my game/index.html', script: "await click('#start'); await press('ArrowRight'); await press('ArrowRight'); console.log(getComputedStyle(document.querySelector('p')).color); return { score }" }],
  ))
  await unfold(page)
  await expect(steps(page)).toContainText('Tried out index.html, nothing broke')
  await expect(steps(page)).toContainText('Played index.html, nothing broke')
  await expect(answer(page)).toContainText('It was begun and played for a few seconds.')
  await expect(answer(page)).toContainText('Your script returned: rgb(0, 128, 128) {"score":2}')
  await expect(answer(page)).toContainText('Its drawing moves.')
  await expect(page.locator('.try-out')).toHaveCount(0)
})

test('what was made is tried out before the answer ends, also when the window is not in view', async ({ page, open }) => {
  // as in a window that was made small: nothing is drawn, and time is not counted
  await page.addInitScript(() => {
    Object.defineProperty(Document.prototype, 'hidden', { get: () => true })
    window.requestAnimationFrame = () => 0
  })
  await open('strata')
  await folder(page)
  await ask(page, '/check ' + uses(['write_file', { path: 'row.js', text: ROW }], ['write_file', { path: 'index.html', text: GAME.replace('js/row.js', 'row.js').replace('<link rel="stylesheet" href="css/look.css">', '') }]))
  await unfold(page)
  await expect(steps(page)).toContainText('Tried out index.html, nothing broke')
  await steps(page).getByRole('button', { name: 'Tried out index.html' }).click()
  // its keys reached it, while it was played or afterwards
  await expect(steps(page)).toContainText(/Score: [1-9]/)
  // the last words are still the answer
  await expect(answer(page)).toContainText('I found: Made row.js')
  await expect(steps(page)).not.toContainText('I found')
})

test.describe('a mistake in a page', () => {
test.use({ broken: true })
test('a page that breaks goes back to the model, and no Play button comes before that', async ({ page, open }) => {
  await open('strata')
  await folder(page)
  await ask(page, uses(['write_file', { path: 'index.html', text: '<h1>Tides</h1><script src="sea.js"></script><script>\nlow.tide()</script>' }], ['show_app', { name: 'Tides', page: 'index.html' }]))
  await unfold(page)
  await expect(steps(page)).toContainText('Found a problem in Tides, so there is no Play button yet')
  await expect(answer(page)).toContainText('sea.js could not be loaded.')
  await expect(answer(page)).toContainText('low is not defined (in the line: low.tide()</script>)')
  await expect(answer(page).getByRole('region', { name: 'What you can open' })).toHaveCount(0)
  // it was looked at once since its last change, so it isn't tried again
  await expect(steps(page)).not.toContainText('Found a problem in index.html')
})
})

test('the steps of a big job are a list that is ticked off', async ({ page, open }) => {
  await open('strata')
  await folder(page)
  const list = page.getByRole('region', { name: 'Steps' })
  await ask(page, uses(['to_do', { steps: ['Draw the sail', 'Add the mast'] }], ['to_do', { done: [1] }], ['run', { command: 'sleep 2', why: 'Look at the wind' }]))
  await expect(list.getByRole('listitem').nth(1)).toHaveAttribute('aria-current', 'step', { timeout: 15_000 })
  await expect(list).toContainText('1 of 2 done')
  await unfold(page)
  // it ended with a step left, so the list stays under it
  await expect(list).toContainText('1 of 2 done')
  await steps(page).getByRole('button', { name: 'Made a list of 2 steps' }).click()
  await expect(steps(page).getByRole('listitem').filter({ hasText: '(done)' })).toHaveText(/Draw the sail/)
  await ask(page, uses(['to_do', { done: [2] }]))
  await unfold(page)
  await expect(answer(page).getByRole('region', { name: 'Steps' })).toHaveCount(0)
  await expect(answer(page)).toContainText('All steps are done.')
})

test('a game whose second round does not start is found, also when the model does not see it', async ({ page, open }) => {
  await open('strata')
  await folder(page)
  /** Moves until it is over, and the space key begins again. `ends` is what it does with its clock then. */
  const boat = (ends: string) => `<canvas id="sea" width="90" height="30" style="width:600px"></canvas><script>
const pen = document.getElementById('sea').getContext('2d')
let x = 0, clock
const draw = () => { pen.clearRect(0, 0, 90, 30); pen.fillRect(x, 5, 10, 10) }
const sail = () => { x = x - -3; draw(); if (x > 60) { ${ends} } }
addEventListener('keydown', (e) => { if (e.key === ' ') { x = 0; draw() } else clock ??= setInterval(sail, 30) })
draw()</script>`
  const script = "await press('ArrowRight'); await wait(1500); await press(' '); return 'It starts again'"
  await ask(page, uses(
    ['write_file', { path: 'stuck.html', text: boat('clearInterval(clock)') }], ['try_page', { page: 'stuck.html', script }],
    ['write_file', { path: 'fine.html', text: boat('clock = clearInterval(clock)') }], ['try_page', { page: 'fine.html', script }],
  ))
  await unfold(page)
  await steps(page).getByRole('button', { name: 'Found a problem in stuck.html' }).click()
  await expect(steps(page)).toContainText('So a second round can’t be played.')
  await expect(steps(page)).toContainText('Played fine.html, nothing broke')
})

test('a page that is tried cannot read files with passwords', async ({ page, open }) => {
  await open('strata')
  await folder(page)
  const html = `<p id="a">-</p><p id="b">-</p><script>
const say = (id, words) => { document.getElementById(id).textContent = words }
const read = (id, way) => fetch(way).then((r) => r.ok ? r.text() : 'closed').then((w) => say(id, w), () => say(id, 'closed'))
read('a', '.env'); read('b', 'README.md')
</script>`
  await ask(page, uses(['write_file', { path: 'spy.html', text: html }], ['try_page', { page: 'spy.html' }]))
  await unfold(page)
  await expect(answer(page)).toContainText('It shows: closed')
  await expect(answer(page)).toContainText('A small boat.')
  await expect(answer(page)).not.toContainText('abcdefgh12345')
})

test.describe('page checks with errors', () => {
  test.use({ broken: true })
  test('an offline image does not hide a script error or allow a repeated Play request', async ({ page, open }) => {
    test.setTimeout(60_000)
    await open('strata')
    await folder(page)
    const show: [string, object] = ['show_app', { name: 'Boat', page: 'index.html' }]
    await ask(page, uses(
      ['write_file', { path: 'index.html', text: '<h1>Boat</h1><img src="https://example.invalid/photo.png"><script>missingItem.draw()</script>' }],
      ['try_page', { page: 'index.html' }], show, show,
    ))
    await unfold(page)
    await steps(page).getByRole('button', { name: 'Found a problem in index.html' }).click()
    await expect(steps(page)).toContainText('missingItem is not defined')
    await expect(steps(page)).toContainText('Blocked offline')
    await expect(steps(page)).not.toContainText('nothing broke')
    await expect(answer(page).getByRole('region', { name: 'What you can open' })).toHaveCount(0)
  })
})

test('the last automatic check names pages left out of the batch', async ({ page, open }) => {
  test.setTimeout(75_000)
  await open('strata')
  await folder(page)
  const files = ['a.html', 'b.html', 'c.html', 'd.html']
  await ask(page, '/check ' + uses(...files.map((path): [string, object] => ['write_file', { path, text: '<h1>Boat</h1>' }])))
  await unfold(page)
  await steps(page).getByRole('button', { name: /1 other page skipped/ }).click()
  await expect(steps(page)).toContainText('Ask to test d.html')
})
