import { expect, test } from 'vitest'
import rust from '../../phone/src/allowed.rs?raw'

/** They keep what is being written on the PC, and a phone keeps its own. */
const ONLY_ON_PC = ['recover_drafts', 'repo_request', 'save_drafts']

const screens = Object.values(import.meta.glob<string>(['../**/*.ts', '../**/*.tsx', '!../**/*.test.ts'], { query: '?raw', import: 'default', eager: true })).join('\n')
const allowed = [...rust.slice(rust.indexOf('= ['), rust.indexOf('];')).matchAll(/"([a-z_]+)"/g)].map((m) => m[1]!)

test('a phone may ask for everything its screens ask for', () => {
  const asked = new Set([...screens.matchAll(/\bcall(?:<[^(]*>)?\(\s*'([a-z_]+)'/g)].map((m) => m[1]!))
  expect(asked.size).toBeGreaterThan(70)
  expect([...asked].filter((name) => !allowed.includes(name)).sort()).toEqual(ONLY_ON_PC)
})

test('and for nothing else', () => {
  expect(allowed.filter((name) => !screens.includes(`'${name}'`))).toEqual([])
  expect(new Set(allowed).size).toBe(allowed.length)
})
