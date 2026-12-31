import type { Locator } from 'playwright/test'
import { answer, ask, expect, pickModel, test } from './run'

/** The row meets the inside edge of its own panel, including fractional widths and its one-pixel border. */
async function flush(panel: Locator, row: Locator, at: 'top' | 'bottom') {
  await expect(row).toBeVisible()
  const [p, r] = await Promise.all([panel.boundingBox(), row.boundingBox()])
  const rect = await panel.evaluate(el => ({
    top: el.clientTop, bottom: parseFloat(getComputedStyle(el).borderBottomWidth),
    left: el.clientLeft, right: parseFloat(getComputedStyle(el).borderRightWidth),
  }))
  const bottom = (b: NonNullable<typeof p>) => b.y + b.height
  expect(Math.abs(at === 'top' ? r!.y - p!.y - rect.top : bottom(p!) - bottom(r!) - rect.bottom)).toBeLessThan(1.1)
  expect(Math.abs(r!.x - p!.x - rect.left)).toBeLessThan(1.1)
  expect(Math.abs(p!.x + p!.width - r!.x - r!.width - rect.right)).toBeLessThan(1.1)
}

test('small actions have no hover tile; sidebar and menu rows meet their edges', async ({ open, page }) => {
  await open('strata,ollama')
  const sidebar = page.locator('.side-links:not(.bottom)')
  const search = sidebar.getByRole('button', { name: 'Search' })
  const skills = sidebar.getByRole('button', { name: 'Skills' })
  for (const [row, edge] of [[search, 'top'], [skills, 'bottom']] as const) {
    await row.hover()
    await flush(sidebar, row, edge)
    await expect(row).not.toHaveCSS('background-color', 'rgba(0, 0, 0, 0)')
  }
  const footer = page.locator('.side-links.bottom')
  await flush(footer, footer.getByRole('button', { name: 'Settings' }), 'top')
  await flush(footer, footer.getByRole('button', { name: 'Settings' }), 'bottom')

  const picker = page.getByRole('button', { name: 'Choose a model' })
  await picker.click()
  const menu = page.locator('.menu.model-menu'), last = menu.locator('.model-row .item').last()
  await last.click()
  await picker.click()
  await expect(last).toHaveAttribute('aria-pressed', 'true')
  await flush(menu, last, 'bottom')
  await expect(last).not.toHaveCSS('background-color', 'rgba(0, 0, 0, 0)')
  await page.keyboard.press('Escape')

  await pickModel(page, 'qwen3:8b')
  await page.locator('.box-button').filter({ has: page.locator('.bars-word') }).click()
  const effort = page.locator('.menu.effort-menu')
  await flush(effort, effort.locator('.item').last(), 'bottom')
  await page.keyboard.press('Escape')

  await page.getByRole('button', { name: 'Add to your message', exact: true }).click()
  const plus = page.locator('.menu.plus-menu')
  await flush(plus, plus.locator('.item').first(), 'top')
  await flush(plus, plus.locator('.item').last(), 'bottom')
  await page.keyboard.press('Escape')

  await ask(page, 'About rivers')
  const copy = answer(page).getByRole('button', { name: 'Copy answer' })
  await copy.hover()
  await expect(copy).toHaveCSS('background-color', 'rgba(0, 0, 0, 0)')
  await copy.focus()
  await page.keyboard.press('Tab')
  await expect(answer(page).getByRole('button', { name: 'Try again' })).toHaveCSS('outline-style', 'solid')
  await page.locator('.bubble').click({ button: 'right' })
  const popup = page.locator('.menu.popup')
  await flush(popup, popup.locator('.item').first(), 'top')
  await flush(popup, popup.locator('.item').last(), 'bottom')
})
