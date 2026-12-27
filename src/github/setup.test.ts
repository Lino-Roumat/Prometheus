import { expect, test, vi } from 'vitest'
import { shell } from '../host'
import { get, set } from '../store'
import { downloadRepo } from './state'
import type { Project } from '../types'

vi.mock('../host', () => ({ shell: vi.fn(), call: vi.fn(), asProblem: (e: unknown) => e }))

test('cancelling the folder picker leaves the project untouched and allows retry', async () => {
  const before = { id: 'one', name: 'Boat', folder: null, repo: null } as Project
  const after = { ...before, folder: 'chosen/boat', repo: { name: 'lino/boat' } }
  set({ projects: [before], downloads: {} })
  const choose = vi.mocked(shell)
  choose.mockResolvedValueOnce(null).mockResolvedValueOnce(after)
  await downloadRepo('one', 'lino/boat')
  expect(get().projects).toEqual([before])
  expect(get().downloads).toEqual({})
  await downloadRepo('one', 'lino/boat')
  expect(choose).toHaveBeenCalledTimes(2)
  expect(get().projects).toEqual([after])
  expect(get().downloads).toEqual({})
})
