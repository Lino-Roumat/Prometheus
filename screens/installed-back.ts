// Goes back to an earlier backup in the installed app and returns to today, only with the buttons a person has.

import type { Page } from 'playwright'
import { installedApp } from './installed.ts'

const NAME = 'Made after the backup'
const wait = (ms: number) => new Promise((ok) => setTimeout(ok, ms))
const ask = (app: Page, command: string, args: object) => app.evaluate(([c, a]) => (window as any).__TAURI_INTERNALS__.invoke(c, a), [command, args] as const)
const start = (app: Page) => ask(app, 'call', { name: 'start', args: {} })

/** Chooses a backup by its file name, or the first in the list, and waits until the app is back with it. */
async function goBack(chosen?: string) {
  const app = await installedApp()
  await app.getByRole('button', { name: 'Settings', exact: true }).click()
  await app.getByRole('button', { name: 'Manage backups' }).click()
  const dialog = app.getByRole('dialog', { name: 'Backup and recovery' })
  const list = dialog.getByRole('combobox', { name: 'Saved backup' })
  if (chosen) await list.selectOption(chosen)
  const name = await list.inputValue()
  await dialog.getByRole('button', { name: 'Use this backup' }).click()
  await app.getByRole('dialog', { name: /^Go back to/ }).getByRole('button', { name: 'Use this backup' }).click()
  const until = Date.now() + 90_000
  while (Date.now() < until) {
    await wait(1000)
    // it closes and opens again meanwhile, so nobody may answer for a moment
    const now = await installedApp().then(start).catch(() => null)
    if (now?.notice?.detail !== name) continue
    if (now.notice.code !== 'went_back') throw Error(`Could not go back to ${name}: ${now.notice.code}`)
    await (await installedApp()).getByRole('alert').filter({ hasText: 'Prometheus went back to the backup' }).waitFor()
    return { name, made: now.projects.some((p: { name: string }) => p.name === NAME) }
  }
  throw Error(`The app did not come back with ${name}`)
}

const app = await installedApp()
const { copy } = await ask(app, 'check_copy', { selected: null })
await ask(app, 'call', { name: 'save_project', args: { name: NAME } })
if ((await goBack(copy.name)).made) throw Error('The app did not go back')
const today = await goBack()
if (!today.name.endsWith('-back.db')) throw Error(`${today.name} is first in the list, not what was there before`)
if (!today.made) throw Error('What was there before did not come back')
console.log('Went back to an earlier backup and returned')
process.exit(0)
