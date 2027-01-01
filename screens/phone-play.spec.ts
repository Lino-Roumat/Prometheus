import { folder, uses } from './boat'
import { answer } from './run'
import { back, expect, menu, say, test, tellPc } from './phones'

const game = '<!doctype html><title>Tiny Boat</title><body><p id="score">0</p><script src="move.js"></script></body>'
const script = 'let n=0;addEventListener("keydown",e=>{if(e.key==="ArrowRight")document.getElementById("score").textContent=String(++n)})'

test('a linked-folder HTML Play card opens a sealed touch-playable page on the phone', async ({ page: pc, add }) => {
  test.slow()
  const { phone, pc: address } = await add('strata')
  await folder(pc)
  await phone.reload()
  await menu(phone, 'Projects')
  await phone.getByRole('button', { name: 'Boat', exact: true }).tap()
  await say(phone, uses(['write_file', { path: 'index.html', text: game }],
    ['write_file', { path: 'move.js', text: script }], ['show_app', { name: 'Tiny Boat', page: 'index.html' }]))
  const card = answer(phone).getByRole('region', { name: 'What you can open' })
  await expect(card.getByText('Opens on your phone')).toBeVisible({ timeout: 15_000 })
  await card.getByRole('button', { name: 'Play Tiny Boat' }).tap()
  const dialog = phone.getByRole('dialog', { name: 'Tiny Boat' })
  const frame = dialog.locator('iframe')
  await expect(frame).toHaveAttribute('sandbox', 'allow-scripts allow-forms')
  const board = dialog.frameLocator('iframe')
  await expect(board.locator('#score')).toHaveText('0')
  await board.getByRole('button', { name: 'right', exact: true }).tap()
  await expect(board.locator('#score')).toHaveText(/^[1-9]/)
  const app = await tellPc<{ apps: Record<string, unknown> }>(address, 'call', 'start', {})
  expect(app.apps).toEqual({})
  await dialog.getByRole('button', { name: 'Close', exact: true }).tap()
  await expect(dialog).toHaveCount(0)
  await expect(card.getByRole('button', { name: 'Play Tiny Boat' })).toBeVisible()
  await card.getByRole('button', { name: 'Play Tiny Boat' }).tap()
  await expect(board.locator('#score')).toHaveText('0')
  await back(phone)
  await expect(dialog).toHaveCount(0)
  await menu(phone, 'Crafts')
  await phone.getByRole('button', { name: 'Tiny Boat', exact: true }).tap()
  await expect(board.locator('#score')).toHaveText('0')
  await board.getByRole('button', { name: 'right', exact: true }).tap()
  await expect(board.locator('#score')).toHaveText(/^[1-9]/)
})
