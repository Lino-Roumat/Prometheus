import { folder, uses } from './boat'
import { answer, ask, expect, test } from './run'

test('every step has a picture of its own, and Nano does what the model does', async ({ page, open }) => {
  await open('strata')
  await folder(page)
  const status = answer(page).getByRole('status')
  const nano = status.locator('[data-mood]')
  // a long file: what is being written shows before the step is there
  const text = `export const flag = 1 // ${'red '.repeat(30)}\n`
  await ask(page, `Use: list_files {} then slow write_file ${JSON.stringify({ path: 'src/flag.js', text })}`)
  await expect(status).toHaveText('Coding flag.js')
  await expect(nano).toHaveAttribute('data-mood', 'code')
  await expect(answer(page).getByText(/Worked for/)).toBeVisible({ timeout: 15_000 })

  await ask(page, uses(['list_files', {}], ['read_file', { path: 'README.md' }], ['find_text', { text: 'height' }], ['edit_file', { path: 'src/sail.js', old_text: 'height = 4', new_text: 'height = 6' }]))
  await expect(page.getByRole('article')).toHaveCount(2)
  await expect(answer(page).getByText(/Worked for/)).toBeVisible({ timeout: 15_000 })
  await answer(page).getByRole('button', { name: /Worked for/ }).click()
  const icons = await answer(page).locator('.steps .step:not(:has-text("Thought for")) > svg:first-child path').evaluateAll((all) => all.map((p) => p.getAttribute('d')))
  // the four steps, and the copy that was made before the first change
  expect(new Set(icons).size).toBe(icons.length)
  expect(icons.length).toBeGreaterThanOrEqual(5)
})

test('Nano builds while a page is written into the answer', async ({ page, open }) => {
  await open('strata')
  await ask(page, `Write this:\n\`\`\`html\n<!doctype html><title>Boats</title>${'<p>a boat</p> '.repeat(150)}\n\`\`\``)
  const status = answer(page).getByRole('status')
  await expect(status.locator('[data-mood=build]')).toBeVisible()
  await expect(status).toContainText('Building')
  await expect(answer(page).getByText(/Worked for/)).toBeVisible({ timeout: 15_000 })
  await expect(status.locator('[data-mood=idle]')).toBeVisible()
})
