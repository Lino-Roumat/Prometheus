import type { Page } from 'playwright/test'
import { folder, uses } from './boat'
import { answer, ask, box, expect, test } from './run'

const dialog = (page: Page) => page.getByRole('dialog')
const bubbles = (page: Page) => page.locator('.bubble')

async function talk(page: Page, ...all: string[]) {
  for (const words of all) {
    await ask(page, words)
    await expect(answer(page)).toContainText(`You said: ${words}`)
    await expect(answer(page).getByText(/Worked for/)).toBeVisible()
  }
}

async function remove(page: Page, words: string) {
  await bubbles(page).getByText(words, { exact: true }).hover()
  await page.locator('.question', { hasText: words }).getByRole('button', { name: 'Delete message' }).click()
}

test('a message goes with its answer and all that came after, once the person says so', async ({ page, open }) => {
  await open('ollama')
  await talk(page, 'one', 'two', 'three')
  await remove(page, 'two')
  await expect(dialog(page)).toContainText('Its answer and everything that came after go too.')
  await dialog(page).getByRole('button', { name: 'Cancel' }).click()
  await expect(bubbles(page)).toHaveText(['one', 'two', 'three'])

  // the last one, from the menu of the right mouse button
  await bubbles(page).last().click({ button: 'right' })
  await page.locator('.popup').getByRole('button', { name: 'Delete message' }).click()
  await expect(dialog(page)).toContainText('Its answer goes too.')
  await dialog(page).getByRole('button', { name: 'Delete' }).click()
  await expect(bubbles(page)).toHaveText(['one', 'two'])

  await remove(page, 'two')
  await dialog(page).getByRole('button', { name: 'Delete' }).click()
  await expect(bubbles(page)).toHaveText(['one'])
  await page.reload()
  await page.locator('.chat-link').first().click()
  await expect(bubbles(page)).toHaveText(['one'])
  await expect(page.getByRole('article')).toHaveCount(1)

  // the first one takes the whole chat with it
  await remove(page, 'one')
  await expect(dialog(page).getByRole('heading')).toHaveText('Delete the whole chat?')
  await dialog(page).getByRole('button', { name: 'Delete' }).click()
  await expect(page.locator('.chat-row')).toHaveCount(0)
  await expect(bubbles(page)).toHaveCount(0)
  await expect(box(page)).toBeVisible()
})

test('the answer before comes back when the new one was stopped', async ({ page, open }) => {
  await open('ollama')
  await ask(page, 'write slowly')
  await expect(answer(page)).toContainText('word60', { timeout: 10_000 })
  await expect(answer(page).getByText(/Worked for/)).toBeVisible()
  await answer(page).getByRole('button', { name: 'Try again' }).click()
  await expect(answer(page)).toContainText('word3')
  await expect(answer(page)).not.toContainText('word60')
  await page.getByRole('button', { name: 'Stop', exact: true }).click()
  await answer(page).getByRole('button', { name: 'Resume task' }).click()
  await expect(dialog(page)).toContainText('Continue without the old answer?')
  await dialog(page).getByRole('button', { name: 'Cancel' }).click()
  await answer(page).getByRole('button', { name: 'Bring back the old answer' }).click()
  await expect(answer(page)).toContainText('word60')
  await expect(answer(page).getByText(/Worked for/)).toBeVisible()
  await expect(page.getByRole('button', { name: 'Bring back the old answer' })).toHaveCount(0)
})

test('what an answer changed in the project can be undone as it goes', async ({ page, open }) => {
  await open('strata')
  await folder(page)
  const edit = (from: number, to: number) => uses(['edit_file', { path: 'src/sail.js', old_text: `height = ${from}`, new_text: `height = ${to}` }])
  const changed = answer(page).getByRole('region', { name: 'What changed' })
  await ask(page, edit(4, 6))
  await expect(changed).toBeVisible({ timeout: 15_000 })
  await ask(page, edit(6, 9))
  await expect(page.getByRole('article')).toHaveCount(2)
  await expect(changed).toBeVisible({ timeout: 15_000 })
  await page.locator('.question').last().hover()
  await page.locator('.question').last().getByRole('button', { name: 'Delete message' }).click()
  await dialog(page).getByRole('switch', { name: 'Also undo what changed in the files of the project' }).click()
  await dialog(page).getByRole('button', { name: 'Delete' }).click()
  await expect(page.getByRole('article')).toHaveCount(1)
  // the file is as the first answer left it, or there would be no such words in it
  await ask(page, edit(6, 7))
  await expect(page.getByRole('article')).toHaveCount(2)
  await expect(changed).toBeVisible({ timeout: 15_000 })
  await changed.getByRole('button', { name: /sail\.js/ }).click()
  await expect(changed.locator('.diff .removed')).toHaveText('-export const height = 6\n')
})

test('a length limit on an edited question leaves the old answer available', async ({ page, open }) => {
  await open('ollama')
  await talk(page, 'original')
  await bubbles(page).first().hover()
  await page.getByRole('button', { name: 'Edit question' }).click()
  const edit = page.getByRole('textbox', { name: 'Edit question' })
  await edit.fill('toolong')
  await edit.press('Enter')
  await expect(answer(page)).toContainText('length limit')
  await answer(page).getByRole('button', { name: 'Bring back the old answer' }).click()
  await expect(answer(page)).toContainText('You said: original')
  await expect(bubbles(page)).toHaveText('original')
})
