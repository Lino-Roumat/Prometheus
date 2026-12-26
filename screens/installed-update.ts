// Saves something in the installed app ("write"), or checks that it is still there after an update ("read").

import { installedApp } from './installed.ts'

const app = await installedApp()
const call = (name: string, args: object) => app.evaluate(([n, a]) => (window as any).__TAURI_INTERNALS__.invoke('call', { name: n, args: a }), [name, args] as const)
const kept = { name: 'Kept through the update', instructions: 'Stay here.' }

if (process.argv[2] === 'write') await call('save_project', kept)
const { projects, notice } = await call('start', {})
if (process.argv[2] === 'backup') {
  const check = (selected: string | null) => app.evaluate((selected) => (window as any).__TAURI_INTERNALS__.invoke('check_copy', { selected }), selected)
  const copy = await check(null)
  const again = await check(copy.copy.name)
  if (again.projects !== projects.length || again.copy.kind !== 'manual') throw Error('Recovery preview did not match the saved workspace')
}
if (process.argv[2] === 'recovered' && notice?.code !== 'restored') throw Error('Expected to start from the tested backup')
const found = projects.filter((p: typeof kept) => p.name === kept.name && p.instructions === kept.instructions).length
console.log(`${found} saved`)
process.exit(found === 1 ? 0 : 1)
