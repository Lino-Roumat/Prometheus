import { menu, say, test, wishes } from './phones'
import { expect } from './run'

test('a phone begins a game, plays it by touch, and keeps its numbers', async ({ add }) => {
  const { phone } = await add('strata')
  await menu(phone, 'Creations')
  await phone.getByRole('button', { name: 'Make a game' }).tap()
  await phone.getByRole('dialog', { name: 'Make a game' }).getByRole('button', { name: 'Jumping game' }).tap()
  await phone.getByRole('button', { name: 'Coin Hop' }).tap()
  const game = phone.frameLocator('iframe')
  await expect(game.getByRole('button', { name: 'Start', exact: true })).toBeVisible()
  await expect(game.getByText('Arrow keys')).toBeHidden()
  await game.getByRole('button', { name: 'Start', exact: true }).tap()
  await expect(game.locator('.kit-bar')).toContainText('Lives 3')
  // a finger that stays on the button walks on
  await game.getByRole('button', { name: 'right', exact: true }).hover()
  await phone.mouse.down()
  await expect(game.locator('.kit-bar')).toContainText(/Score [1-9]/)
  await phone.mouse.up()
  await game.getByRole('button', { name: 'Show the sliders' }).tap()
  await game.getByRole('slider', { name: 'Speed 220' }).fill('300')
  await phone.getByRole('button', { name: 'Keep it in the game' }).tap()
  await expect(phone.getByRole('group', { name: 'Versions' })).toContainText('2 of 2')
})

test('a phone draws a sprite with a finger', async ({ add }) => {
  const { phone } = await add('strata')
  await menu(phone, 'Creations')
  await phone.getByRole('button', { name: 'Make a game' }).tap()
  await phone.getByRole('dialog', { name: 'Make a game' }).getByRole('button', { name: 'Seen from above' }).tap()
  await phone.getByRole('button', { name: 'Lost Key' }).tap()
  await phone.getByRole('button', { name: 'Change the sprites' }).tap()
  const maker = phone.getByRole('dialog', { name: 'Sprite maker' })
  await expect(maker.getByLabel('Name of the sprite for “Hero”')).toHaveValue('knight')
  // nothing sticks out but the row that scrolls sideways, and a finger finds everything
  const wrong = await maker.evaluate((d) => [...d.querySelectorAll('button, input')].flatMap((e) => {
    const r = (e.closest('label') ?? e).getBoundingClientRect()
    const out = !e.closest('.sprite-uses') && (r.right > innerWidth + 1 || r.left < -1)
    return out || r.height < 43 || r.width < 43 ? [`${e.getAttribute('aria-label') ?? e.textContent} ${Math.round(r.width)} by ${Math.round(r.height)}`] : []
  }))
  expect(wrong).toEqual([])
  expect(await maker.evaluate((d) => [d, ...d.querySelectorAll('*')].filter((e) => e.scrollWidth > e.clientWidth + 1 && getComputedStyle(e).overflowX === 'auto').map((e) => e.className))).toEqual(['sprite-uses'])
  if (process.env.SHOTS) await phone.screenshot({ path: `${process.env.SHOTS}/sprite-maker-phone.png` })
  await maker.getByRole('button', { name: 'purple' }).tap()
  const box = (await maker.getByRole('application').boundingBox())!
  await phone.touchscreen.tap(box.x + box.width / 32, box.y + box.height / 32)
  await expect(maker.getByRole('button', { name: 'Undo' })).toBeEnabled()
  await maker.getByRole('button', { name: 'Keep it in the game' }).tap()
  await expect(maker).toHaveCount(0)
  await expect(phone.getByRole('group', { name: 'Versions' })).toContainText('2 of 2')
})

test('a phone chooses a sound with a finger, and shares the game', async ({ add }) => {
  const { phone } = await add('strata')
  await menu(phone, 'Creations')
  await phone.getByRole('button', { name: 'Make a game' }).tap()
  await phone.getByRole('dialog', { name: 'Make a game' }).getByRole('button', { name: 'Seen from above' }).tap()
  await phone.getByRole('button', { name: 'Lost Key' }).tap()
  await phone.getByRole('button', { name: 'Change the sounds' }).tap()
  const maker = phone.getByRole('dialog', { name: 'Sound maker' })
  await maker.getByRole('button', { name: 'Coin coin' }).tap()
  const wrong = await maker.evaluate((d) => [...d.querySelectorAll('button, input')].flatMap((e) => {
    const r = (e.closest('label') ?? e).getBoundingClientRect()
    return r.right > innerWidth + 1 || r.left < -1 || r.height < 43 || r.width < 43 ? [`${e.getAttribute('aria-label') ?? e.textContent} ${Math.round(r.width)} by ${Math.round(r.height)}`] : []
  }))
  expect(wrong).toEqual([])
  if (process.env.SHOTS) await phone.screenshot({ path: `${process.env.SHOTS}/sound-maker-phone.png` })
  await maker.getByRole('button', { name: 'gem', exact: true }).tap()
  await maker.getByRole('button', { name: 'Keep it in the game' }).tap()
  await expect(maker).toHaveCount(0)
  await expect(phone.getByRole('group', { name: 'Versions' })).toContainText('2 of 2')

  // what is saved on the phone is the whole game
  const row = (name: string) => phone.getByRole('button', { name, exact: true }).last().boundingBox().then((b) => Math.round(b!.y))
  expect(await row('Share your game')).toBe(await row('Close the panel'))
  await phone.getByRole('button', { name: 'Share your game' }).tap()
  const share = phone.getByRole('dialog', { name: 'Share your game' })
  await expect(share).toContainText(' MB')
  if (process.env.SHOTS) await phone.screenshot({ path: `${process.env.SHOTS}/share-phone.png` })
  await share.getByRole('button', { name: 'Save the game' }).tap()
  await expect(share.getByRole('button', { name: 'Saved' })).toBeVisible()
  const [, save] = await wishes(phone)
  expect(save).toMatchObject({ do: 'save', name: 'Lost Key.html' })
  expect(save!.text).toContain('Frank Force')
})

/** The way models write one: only for a keyboard, and wider than a phone. */
const CAVE = `Write this:
\`\`\`html
<!doctype html><title>Cave</title><p id="at"></p><canvas id="map" width="640" height="480"></canvas>
<script>
const hero = { x: 5, y: 5, held: 0 }
const show = () => { at.textContent = hero.x + ' ' + hero.y + ' ' + hero.held }
addEventListener('keydown', (e) => {
  if (e.key === 'ArrowRight') hero.x++
  if (e.key === 'ArrowUp') hero.y--
  if (e.code === 'Space') hero.held++
  show()
})
show()
</script>
\`\`\``

test('a game for a keyboard gets touch buttons, and can be played on a phone', async ({ add }) => {
  const { phone } = await add('strata')
  await say(phone, CAVE)
  await phone.getByRole('button', { name: /^Cave/ }).tap()
  const game = phone.getByRole('complementary', { name: 'Side panel' }).frameLocator('iframe')
  await expect(game.locator('#at')).toHaveText('5 5 0')
  await phone.getByRole('button', { name: 'Add touch buttons' }).tap()
  await expect(phone.getByRole('group', { name: 'Versions' })).toContainText('2 of 2')
  await expect(phone.getByRole('button', { name: 'Add touch buttons' })).toHaveCount(0)
  await game.getByRole('button', { name: 'right' }).tap()
  await game.getByRole('button', { name: 'up', exact: true }).tap()
  await expect(game.locator('#at')).toHaveText('6 4 0')
  // held like a key, it goes on
  const space = game.getByRole('button', { name: 'Space' })
  await space.dispatchEvent('pointerdown', { pointerId: 1 })
  await expect.poll(async () => Number((await game.locator('#at').innerText()).split(' ')[2])).toBeGreaterThan(3)
  await space.dispatchEvent('pointerup', { pointerId: 1 })
  expect(await game.locator('#map').evaluate((c) => c.getBoundingClientRect().width)).toBeLessThanOrEqual(412)
  if (process.env.SHOTS) await phone.screenshot({ path: `${process.env.SHOTS}/touch-keys.png` })
})
