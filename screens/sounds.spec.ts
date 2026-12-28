// The sound maker: what is heard in a game, changed without a model. And that games are silent while they are only tried.
import type { Page } from 'playwright/test'
import { tellPc } from './phones'
import { answer, ask, expect, test } from './run'

const panel = (page: Page) => page.getByRole('complementary', { name: 'Side panel' })
const inside = (page: Page) => panel(page).frameLocator('iframe')
const maker = (page: Page) => page.getByRole('dialog', { name: 'Sound maker' })
const button = (page: Page, name: string) => maker(page).getByRole('button', { name, exact: true })

type Heard = { long: number; loud: number; round: boolean }
/** Notes in each window what goes to the speakers there. */
const listen = (page: Page) => page.addInitScript(() => {
  const heard = ((window as unknown as { heard: object[] }).heard = [] as object[])
  const start = AudioBufferSourceNode.prototype.start
  AudioBufferSourceNode.prototype.start = function (...all) {
    const wave = this.buffer!.getChannelData(0)
    heard.push({ long: this.buffer!.duration, loud: wave.reduce((most, n) => Math.max(most, Math.abs(n)), 0), round: this.loop })
    return start.apply(this, all)
  }
})
const heard = (page: Page) => page.evaluate(() => (window as unknown as { heard: Heard[] }).heard.splice(0))
const heardInside = (page: Page) => inside(page).locator('body').evaluate(() => (window as unknown as { heard: Heard[] }).heard.splice(0))

test('a jump gets another sound, changed by ear, and the game plays it', async ({ page, open }) => {
  await listen(page)
  await open('')
  await page.getByRole('navigation', { name: 'Main' }).getByRole('button', { name: 'Creations' }).click()
  await page.getByRole('button', { name: 'Make a game' }).click()
  await page.getByRole('dialog', { name: 'Make a game' }).getByRole('button', { name: 'Jumping game' }).click()
  const start = inside(page).getByRole('button', { name: 'Start', exact: true })
  await start.click()
  // the music goes round, and the sound of the start is heard once
  await expect.poll(async () => (await heardInside(page)).map((h) => h.round).sort()).toEqual([false, true])

  await panel(page).getByRole('button', { name: 'Change the sounds' }).click()
  await button(page, 'Coin coin').click()
  await expect.poll(() => heard(page)).toHaveLength(1)
  await expect(button(page, 'Keep it in the game')).toBeDisabled()
  await button(page, 'laser').click()
  await maker(page).getByRole('slider', { name: 'Length' }).fill('100')
  await heard(page)
  await button(page, 'Play it').click()
  const [long] = await heard(page)
  await button(page, 'As it was').click()
  const [usual] = await heard(page)
  expect(long!.long).toBeGreaterThan(usual!.long * 2)
  await maker(page).getByRole('slider', { name: 'Height' }).fill('-40')
  await expect(maker(page).getByLabel('Sound for “Coin”')).toHaveValue('my-laser')
  await button(page, 'Another one like it').click()
  if (process.env.SHOTS) await page.screenshot({ path: `${process.env.SHOTS}/sound-maker.png` })
  await button(page, 'Keep it in the game').click()
  await expect(maker(page)).toHaveCount(0)
  await expect(panel(page)).toContainText('2 of 2')
  await expect(page.locator('.bubble').last()).toHaveText('Use the sound “my-laser” for “Coin” in “Coin Hop”.')
  await start.click()
  await expect.poll(async () => (await heardInside(page)).length).toBeGreaterThan(0)
  await inside(page).locator('body').evaluate(() => {
    const { game } = window as unknown as { game: { all(name: string): object[]; remove(one: object): void } }
    game.remove(game.all('coin')[0]!)
  })
  await expect.poll(async () => (await heardInside(page)).some((h) => !h.round && h.loud > 0)).toBe(true)

  await panel(page).getByRole('button', { name: 'Change the sounds' }).click()
  await button(page, 'Music adventure').click()
  await heard(page)
  await button(page, 'boss').click()
  expect(await heard(page)).toEqual([expect.objectContaining({ round: true })])
  await button(page, 'Stop').click()
  await button(page, 'Silent').click()
  await button(page, 'Keep it in the game').click()
  await expect(panel(page)).toContainText('3 of 3')
  await start.click()
  await expect.poll(async () => (await heardInside(page)).map((h) => h.round)).toEqual([false])
})

/** The way models write one without the kit. */
const DUNGEON = `<!doctype html><title>Tiny RPG</title><canvas id="map" width="320" height="320"></canvas><p id="life"></p>
<script>
const hero = { x: 2, hp: 10 }
let gold = 0
function show() { life.textContent = hero.hp + ' life, ' + gold + ' gold' }
addEventListener('keydown', (e) => {
  if (e.key === 'a') hero.hp -= 1
  if (e.key === 'g') gold += 5
  show()
})
show()
</script>`

test('a game without a sound, among the files of a project, gets them without a model', async ({ page, open }) => {
  await listen(page)
  const address = await open('strata')
  await page.getByRole('navigation', { name: 'Main' }).getByRole('button', { name: 'Projects', exact: true }).click()
  await page.getByRole('button', { name: 'New project' }).first().click()
  await page.getByRole('dialog').getByLabel('Name').fill('Tiny RPG')
  await page.getByRole('dialog').getByRole('button', { name: 'Create' }).click()
  await page.locator('aside input[type=file]').setInputFiles([{ name: 'tiny-rpg.html', mimeType: 'text/plain', buffer: Buffer.from(DUNGEON) }])
  await ask(page, 'Use: show_project_file {"name":"tiny-rpg.html"}')
  await expect(answer(page).getByRole('button', { name: 'Copy answer' })).toBeAttached({ timeout: 15_000 })

  await panel(page).getByRole('button', { name: 'Change the sounds' }).click()
  await button(page, 'hero.hp goes down Silent').click()
  await button(page, 'growl').click()
  if (process.env.SHOTS) await page.screenshot({ path: `${process.env.SHOTS}/sounds-old.png` })
  await button(page, 'Keep it in the game').click()
  await expect(panel(page)).toContainText('2 of 2')
  const [project] = await tellPc<{ files: { id: string }[] }[]>(address, 'call', 'projects', {})
  expect(await tellPc<string>(address, 'call', 'file_words', { id: project!.files[0]!.id })).toContain("if (e.key === 'a') { sound('growl'); hero.hp -= 1 }")
  await inside(page).locator('canvas').click()
  await page.keyboard.press('g')
  await page.keyboard.press('a')
  await expect(inside(page).locator('#life')).toHaveText('9 life, 5 gold')
  await expect.poll(async () => (await heardInside(page)).length).toBe(1)
})
