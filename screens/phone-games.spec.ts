import { menu, test } from './phones'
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
