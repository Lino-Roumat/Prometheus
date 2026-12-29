import type { Page } from 'playwright/test'
import { back, box, expect, menu, test } from './phones'
import { answer, steps } from './run'

const dialog = (phone: Page) => phone.getByRole('dialog')
const cell = (phone: Page, name: string) => phone.getByRole('listitem').filter({ has: phone.getByRole('button', { name: `/${name}`, exact: true }) })
const shot = async (page: Page, name: string) => { if (process.env.SHOTS) await page.screenshot({ path: `${process.env.SHOTS}/phone-${name}.png` }) }

test('skills are used, read and got on the phone', async ({ add }) => {
  const { phone } = await add('strata,github')
  await box(phone).tap()
  await box(phone).pressSequentially('/')
  await expect(phone.getByRole('listbox', { name: 'Skills' })).toContainText('Get more skills')
  await shot(phone, 'commands')
  await box(phone).pressSequentially('hum')
  await phone.getByRole('option', { name: '/humanizer' }).tap()
  await expect(box(phone)).toHaveValue('/humanizer ')
  await box(phone).pressSequentially('hello')
  await expect(box(phone)).toHaveValue('/humanizer hello')
  await phone.getByRole('button', { name: 'Send', exact: true }).tap()
  await expect(answer(phone).getByRole('button', { name: 'Copy answer' })).toBeVisible({ timeout: 15_000 })
  await expect(await steps(phone)).toContainText('Used the skill “humanizer”')
  await shot(phone, 'used')

  await menu(phone, 'Skills')
  await expect(phone.getByRole('heading', { name: 'Skills' })).toBeVisible()
  await shot(phone, 'page')
  await cell(phone, 'grill-me').getByRole('switch').tap()
  await expect(cell(phone, 'grill-me').getByRole('switch')).not.toBeChecked()
  await phone.getByRole('button', { name: '/teach', exact: true }).tap()
  await expect(dialog(phone)).toContainText('Needs a project with a folder')
  await shot(phone, 'one')
  await back(phone)
  await expect(dialog(phone)).toHaveCount(0)

  await phone.getByRole('button', { name: 'Get skills' }).tap()
  await shot(phone, 'get')
  await dialog(phone).getByRole('textbox', { name: 'Paste a link from GitHub or skills.sh' }).fill('mara/skills@sea-talk')
  await dialog(phone).getByRole('button', { name: 'Look' }).tap()
  await expect(dialog(phone)).toContainText('Call everybody matey')
  await dialog(phone).getByRole('button', { name: 'Get this skill' }).tap()
  await expect(dialog(phone)).toContainText('You have /sea-talk now')
  await dialog(phone).getByRole('button', { name: 'Use it' }).tap()
  await expect(box(phone)).toHaveValue('/sea-talk ')
})
