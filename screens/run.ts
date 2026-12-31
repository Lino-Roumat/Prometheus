import { spawn, type ChildProcess } from 'node:child_process'
import { existsSync } from 'node:fs'
import { test as base, expect, type Locator, type Page, type Request } from 'playwright/test'

/** Starts the real core with these pretend model apps and opens the interface on it. */
export const test = base.extend<{ open: (apps: string) => Promise<string>; broken: boolean }>({
  /** The page a model makes in this test has a mistake in it, which is not one of the app. */
  broken: [false, { option: true }],
  open: async ({ page, broken }, use, info) => {
    const started: ChildProcess[] = []
    const errors: string[] = []
    page.on('pageerror', (e) => errors.push(e.message))
    // what the page asked last, and what came of it
    const calls = new Map<Request, string>()
    const call = (r: Request) => new URL(r.url()).pathname.startsWith('/api/call/')
    page.on('request', (r) => call(r) && calls.set(r, 'no answer yet'))
    page.on('requestfailed', (r) => call(r) && calls.set(r, r.failure()?.errorText ?? 'failed'))
    page.on('response', (r) => call(r.request()) && calls.set(r.request(), `${r.status()}, still coming`))
    page.on('requestfinished', async (r) => call(r) && calls.set(r, String((await r.response().catch(() => null))?.status())))
    await use(async (apps) => {
      const program = `target/debug/bridge${process.platform === 'win32' ? '.exe' : ''}`
      if (!existsSync(program)) throw new Error('Run "cargo build -p prometheus-trial" first')
      const child = spawn(program, ['dist', apps], { stdio: ['ignore', 'pipe', 'inherit'] })
      started.push(child)
      const address = await new Promise<string>((ok) => child.stdout!.once('data', (d) => ok(String(d).trim())))
      await page.goto(address)
      await expect(page.getByRole('navigation', { name: 'Main' })).toBeVisible()
      return address
    })
    // some failures are seen once in a thousand times and only on GitHub, where the pictures can't always be fetched
    if (info.errors.length) {
      console.log([...calls].slice(-15).map(([r, came]) => `${new URL(r.url()).pathname}: ${came}`).join('\n'))
      console.log(await page.locator('.composer').first().ariaSnapshot({ timeout: 1000 }).catch(() => 'no message box'))
    }
    started.forEach((c) => c.kill())
    if (!broken) expect(errors).toEqual([])
  },
})

export const box = (page: Page) => page.getByRole('textbox', { name: 'Your message' })

export async function ask(page: Page, words: string) {
  await box(page).fill(words)
  // right after the start the models are still being looked for, and nothing can be sent yet
  await expect(page.getByRole('button', { name: 'Send', exact: true })).toBeEnabled()
  await box(page).press('Enter')
}

/** Picks a model in the message box. */
export async function pickModel(page: Page, name: string) {
  await page.getByRole('button', { name: 'Choose a model' }).click()
  await page.getByRole('textbox', { name: 'Find a model' }).fill(name)
  await page.keyboard.press('Enter')
  await expect(page.getByRole('button', { name: 'Choose a model' })).toContainText(name)
}

export const answer = (page: Page) => page.getByRole('article').last()
/** Opens the closed line behind which conversations said something to each other, and gives back what is there. */
export async function unfold(group: Locator) {
  const line = group.locator('.between-line')
  await line.click()
  await expect(line).toHaveAttribute('aria-expanded', 'true')
  return group.locator('.between-more')
}
/** The steps of the newest answer, which fold away once it is written. */
export async function steps(page: Page) {
  const line = answer(page).locator('.step-line')
  if ((await line.getAttribute('aria-expanded')) !== 'true') await line.click()
  return answer(page).locator('.steps')
}
export { expect }
