import { boat, uses } from './boat'
import { answer } from './run'
import { expect, menu, say, test } from './phones'

test('repository work is a tap inside the activity on the phone', async ({ page: pc, add }) => {
  test.slow()
  const { phone } = await add('strata,github')
  await boat(pc)
  await phone.reload()
  await menu(phone, 'Projects')
  await phone.getByRole('button', { name: 'My boat', exact: true }).tap()
  await say(phone, uses(['read_file', { path: 'src/sail.js' }], ['write_file', { path: 'src/flag.js', text: 'export const colour = "blue"\n' }]))
  const turn = answer(phone)
  await expect(turn.locator('.under')).toBeVisible({ timeout: 15_000 })
  const changed = turn.getByRole('region', { name: 'What changed' })
  await expect(changed).toContainText('src/flag.js')
  const row = turn.getByRole('button', { name: /^Repository work/ })
  const recap = turn.getByRole('region', { name: 'Repository work' })
  await expect(row).toHaveCount(0)
  await expect(recap).toHaveCount(0)
  await turn.locator('.step-line').tap()
  await expect(row).toHaveText('Repository work · 2 tool calls')
  await expect(row).toHaveAttribute('aria-expanded', 'false')
  await row.tap()
  await expect(recap).toContainText('src/sail.js')
  const b = (await recap.boundingBox())!
  expect(b.x).toBeGreaterThanOrEqual(0)
  expect(b.x + b.width).toBeLessThanOrEqual(phone.viewportSize()!.width)
  await row.tap()
  await expect(recap).toHaveCount(0)
  await expect(changed).toBeVisible()
})
