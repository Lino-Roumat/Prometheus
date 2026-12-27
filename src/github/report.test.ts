import { expect, test } from 'vitest'
import type { Message, Step } from '../types'
import { claimsSend, confirmed, delivery, report } from './report'

const step = (tool: string, shown: object, state: Step['state'] = 'done') => ({ tool, shown, state } as Step)
const receipt = { repo: 'lino/boat', number: 9, sent: true, url: 'https://github.com/lino/boat/pull/9' }
const send = (change: object, state?: Step['state']) => step('open_pull_request', { ...receipt, ...change }, state)

test('a sent card requires a completed write with the corresponding GitHub link', () => {
  expect(confirmed(send({}))).toBe(true)
  for (const change of [{ url: '' }, { url: ' ' }, { number: 90 }, { repo: 'other/boat' }, { sent: false }]) {
    expect(confirmed(send(change))).toBe(false)
  }
  expect(confirmed(send({}, 'failed'))).toBe(false)
  expect(delivery(send({}, 'asking'))).toContain('approval')
  expect(delivery(send({}, 'refused'))).toContain('declined')
  expect(delivery(send({ problem: { code: 'github_unconfirmed' } }, 'failed'))).toContain('not confirmed')
})

test('repository facts distinguish a requested command, a failed check and a partial read', () => {
  const steps = [
    step('read_file', { path: 'a', from: 1, to: 5, of: 12 }), step('read_file', { path: 'a', reused: true }),
    step('read_file', { path: 'b' }, 'failed'), step('run', { command: 'test', code: null }),
    step('read_github', { part: 'checks', number: 4, count: 2, failed: 1 }),
    step('read_github', { part: 'checks', count: 1, incomplete: 1 }), step('max', {}),
  ]
  const facts = report({ steps } as Message)
  expect(facts.calls).toBe(6)
  expect(facts.reads).toEqual(['a'])
  expect(facts.sections).toEqual(['a · Lines 1 to 5 of 12'])
  expect(facts.failed).toBe(1)
  expect(facts.commands[0]).toContain('No confirmed result')
  expect(facts.checks).toEqual([['Checks on #4', '2 test runs, 1 failed'], ['Main branch checks', '1 test run, 1 without a pass']])
})

test('background results are matched by program and Git metadata is excluded', () => {
  const steps = [step('run', { command: 'test', program: 2 }), step('check_program', { program: 2, code: 1 }, 'failed')]
  const changes = ['.git', '.git/HEAD', '.github/workflows/test.yml'].map((path) => ({ path }))
  const facts = report({ steps, changes: { changes } } as Message)
  expect(facts.commands).toEqual(['test · Exit code 1'])
  expect(facts.paths).toEqual(['.github/workflows/test.yml'])
})

test('common send claims without a tool are distinguishable from plans and refusals', () => {
  for (const body of ['I opened PR #3', 'Pull request #13 was created', 'J’ai envoyé la PR']) expect(claimsSend(body)).toBe(true)
  for (const body of ['Should I open a PR?', 'PR #4 was not created', 'I have not sent a PR']) expect(claimsSend(body)).toBe(false)
})

test('empty files and offsets past the end are not counted as reviewed', () => {
  const steps = [
    step('read_file', { path: 'empty' }),
    step('read_file', { path: 'missed', from: 1, to: 1, of: 2, bytes: 0 }),
    step('read_file', { path: 'actual', from: 1, to: 1, of: 2, bytes: 7 }),
  ]
  const facts = report({ steps } as Message)
  expect(facts.reads).toEqual(['actual'])
  expect(facts.sections).toEqual(['actual · Lines 1 to 1 of 2'])
})
