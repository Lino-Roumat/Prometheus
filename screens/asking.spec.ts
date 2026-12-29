// When Prometheus asks before a model creates, deletes or writes to chats: the choice in Settings, and what it changes.

import type { Page } from 'playwright/test'
import { expect, menu, test } from './phones'
import { answer, ask } from './run'

const side = (page: Page) => page.getByRole('navigation', { name: 'Main' })
const card = (page: Page) => page.getByRole('region', { name: 'Needs your approval' })
const choice = (page: Page) => page.getByRole('region', { name: 'When Prometheus asks' })
const pressed = (page: Page, name: string) => expect(choice(page).getByRole('button', { name, exact: true })).toHaveAttribute('aria-pressed', 'true')
const chat = (name: string) => `Use: add_to_prometheus ${JSON.stringify({ what: 'conversation', name, text: 'Write this: In October.' })}`

async function choose(page: Page, name: string) {
  await side(page).getByRole('button', { name: 'Settings', exact: true }).click()
  await choice(page).getByRole('button', { name, exact: true }).click()
  await pressed(page, name)
}

test('the choice in Settings decides whether a new chat waits for a yes', async ({ page, open }) => {
  await open('strata')
  await side(page).getByRole('button', { name: 'Settings', exact: true }).click()
  await pressed(page, 'Creating and deleting')
  await side(page).getByRole('button', { name: 'New chat' }).click()
  await ask(page, chat('Tulips'))
  await expect(card(page)).toContainText('Start this chat?')
  await card(page).getByRole('button', { name: 'Not now' }).click()
  await expect(card(page)).toHaveCount(0)

  await choose(page, 'Never')
  await expect(choice(page)).toContainText('gone for good')
  await page.reload()
  await side(page).getByRole('button', { name: 'Settings', exact: true }).click()
  await pressed(page, 'Never')
  await side(page).getByRole('button', { name: 'New chat' }).click()
  await ask(page, chat('Roses'))
  await expect(side(page).getByRole('button', { name: 'Roses', exact: true })).toBeVisible()
  await expect(answer(page)).toContainText('Started a chat')
  await expect(card(page)).toHaveCount(0)

  // a model may not take the questions away by itself
  await choose(page, 'Always')
  await side(page).getByRole('button', { name: 'New chat' }).click()
  await ask(page, `Use: change_in_prometheus ${JSON.stringify({ what: 'setting', name: 'ask_before_changing_conversations', to: 'never' })}`)
  await expect(card(page)).toContainText('Ask you less often?')
  await card(page).getByRole('button', { name: 'Keep asking' }).click()
  await side(page).getByRole('button', { name: 'Settings', exact: true }).click()
  await pressed(page, 'Always')
})

test('with Always, the main chat shows what it would write and to whom', async ({ page, open }) => {
  await open('strata')
  await choose(page, 'Always')
  await side(page).getByRole('button', { name: 'Projects', exact: true }).click()
  await page.getByRole('button', { name: 'New project' }).first().click()
  await page.getByRole('dialog').getByLabel('Name').fill('Video game')
  await page.getByRole('dialog').getByRole('button', { name: 'Create' }).click()
  await expect(page.getByText('no new thread starts without your yes')).toBeVisible()
  await page.getByRole('button', { name: 'New conversation', exact: true }).first().click()
  await ask(page, 'Write this: The hero is red.')
  await expect(answer(page)).toContainText('The hero is red.')
  await side(page).getByRole('button', { name: /^Video game/ }).first().click()
  await ask(page, `Use: tell_conversations ${JSON.stringify({ message: 'The hero is green now.' })}`)
  await expect(card(page)).toContainText('Write to this chat?')
  await expect(card(page)).toContainText('The hero is green now.')
  await card(page).getByRole('button', { name: 'Send' }).click()
  await expect(card(page)).toHaveCount(0)
  await expect(answer(page)).toContainText('Told, for the next question there')
})

test('the phone has the same choice as the PC', async ({ page, add }) => {
  const { phone } = await add('strata')
  await menu(phone, 'Settings')
  await choice(phone).getByRole('button', { name: 'Always', exact: true }).tap()
  await pressed(phone, 'Always')
  const box = (await choice(phone).getByRole('group', { name: 'Ask before changing chats' }).last().boundingBox())!
  expect(box.x + box.width).toBeLessThanOrEqual(412)
  await side(page).getByRole('button', { name: 'Settings', exact: true }).click()
  await pressed(page, 'Always')
})
