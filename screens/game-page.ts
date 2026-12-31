import type { Page } from 'playwright/test'
import { tellPc } from './phones'

/** Prepare an existing chat without a model, then open its game as a person would. */
export async function savedGame(page: Page, pc: string, title: string) {
  await tellPc(pc, 'call', 'ready', { title: 'Test session', text: 'Play', said: gamePage(title).slice('Write this:\n'.length) })
  await page.reload()
  await page.getByRole('navigation', { name: 'Main' }).getByRole('button', { name: 'Test session', exact: true }).click()
  await page.getByRole('article').getByRole('button', { name: title }).click()
}

// A plain model answer used by the maker, touch and offline sharing tests.
export const gamePage = (title: string) => `Write this:
\`\`\`html
<!doctype html><title>${title}</title>
<button id="begin">Start</button><button id="collect">Collect</button>
<p id="statusLine">Ready</p><canvas id="board" width="300" height="100"></canvas>
<script src="game-deck.js"></script>
<script src="ready-sprites.js"></script>
<script src="ready-sounds.js"></script>
<script src="touch-keys.js"></script>
<script>
const cards = GameDeck.create(['coin', 'coin'])
const hero = { x: 0 }
window.game = { hero }
const pen = board.getContext('2d')
function draw() {
  pen.clearRect(0,0,300,100)
  pen.drawImage(sprite('knight'),hero.x,0)
  pen.drawImage(sprite('slime'),160,0)
  for (const [i,image] of [sprite('key'),sprite('potion'),sprite('door'),sprite('bat'),sprite('gem'),sprite('tree')].entries()) pen.drawImage(image,24*i,40)
}
let score = 0
collect.onclick = () => {
  cards.discard(0)
  cards.draw()
  sound('coin'); score++
  statusLine.textContent = 'Lives 3 Score ' + score
}
begin.onclick = () => {
  begin.hidden = true
  statusLine.textContent = 'Lives 3 Score 0'
  sound('start')
  music('adventure')
  draw()
}
addEventListener('keydown', e => {
  if (begin.hidden && e.key === 'ArrowRight') {
    hero.x += 32
    collect.click()
    draw()
  }
})
touchKeys('ArrowRight')
draw()
</script>
\`\`\``
