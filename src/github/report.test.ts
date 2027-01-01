import { expect, test } from 'vitest'
import type { Message, Step } from '../types'
import { claimsSend, confirmed, delivery, report, reports, unconfirmedReply } from './report'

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
  const facts = report({ steps } as Message, true)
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
  const facts = report({ steps, changes: { changes } } as Message, true)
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
  const facts = report({ steps } as Message, true)
  expect(facts.reads).toEqual(['actual'])
  expect(facts.sections).toEqual(['actual · Lines 1 to 1 of 2'])
})

const record = (id: string, steps: Step[], changes: Message['changes'] = null) => ({ id, steps, changes } as Message)
const edits = (state: NonNullable<Message['changes']>['state'], ...paths: string[]): NonNullable<Message['changes']> => ({
  state, cutShort: false, leftOut: {}, changes: paths.map(path => ({ path, kind: 'changed' })),
})

test('linked projects do not make question, plan, skill or unrelated tools into repository work', () => {
  const unrelated = record('no-work', ['ask_person', 'plan', 'to_do', 'use_skill', 'web_search', 'read_project_file', 'calculate', 'more_tools', 'unknown', 'max'].map(name => step(name, {}, 'failed')))
  for (const linked of [true, false]) {
    expect(report(unrelated, linked)).toMatchObject({ calls: 0, failed: 0, reads: [], paths: [], sends: [] })
    expect(reports([unrelated], linked, false)).toEqual([])
  }
  const folder = record('local', [step('read_file', { path: 'a', from: 1, to: 1, of: 1, bytes: 2 }), step('run', { command: 'check' })], edits('done', 'a'))
  expect(reports([folder], false, false)).toEqual([])
  expect(report(folder, true)).toMatchObject({ calls: 2, reads: ['a'], paths: ['a'] })
  const historical = record('old-repo', [...folder.steps, step('read_github', { number: 2 })], folder.changes)
  expect(report(historical, false)).toMatchObject({ calls: 3, reads: ['a'], paths: ['a'] })
  const list = record('global-list', [...folder.steps, step('list_repositories', {})], folder.changes)
  expect(report(list, false)).toMatchObject({ calls: 1, reads: [], paths: [] })
  const unavailable = record('unavailable-repo', [...folder.steps, step('read_github', {}, 'failed')], folder.changes)
  expect(report(unavailable, false)).toMatchObject({ calls: 1, failed: 1, reads: [], paths: [] })
  expect(reports([record('saved-change', [], edits('done', 'a'))], true, false)[0]?.facts.paths).toEqual(['a'])
})

test('grouped reports preserve record-specific program results, file histories, checks and every send outcome', () => {
  const failedSend = send({ sent: false, url: '', problem: { code: 'github_unconfirmed' } }, 'failed')
  const first = record('original', [
    step('read_file', { path: 'a', from: 1, to: 1, of: 2, bytes: 3 }),
    step('run', { command: 'test first', program: 2 }),
    step('read_github', { number: 9, part: 'checks', count: 2, failed: 1 }),
    send({}), step('ask_person', {}),
  ], edits('undone', 'a', '.git/HEAD'))
  const final = record('continued', [
    step('read_file', { path: 'a', from: 2, to: 2, of: 2, bytes: 3 }),
    step('run', { command: 'test next', program: 2 }), step('check_program', { program: 2, code: 1 }, 'failed'),
    step('run', { command: 'deploy' }, 'refused'), step('read_github', { number: 9, part: 'checks', count: 2 }),
    failedSend, send({ sent: false }, 'refused'), step('web_search', {}, 'failed'),
  ], edits('done', 'a', 'b'))
  const empty = record('question-only', [step('ask_person', {})])
  const all = [first, empty, final]
  const got = reports(all, true, false)
  expect(got.map(p => [p.m.id, p.part, p.facts.calls])).toEqual([['original', 1, 4], ['continued', 3, 7]])
  expect(got[0]!.m).toBe(first)
  expect(got[1]!.m).toBe(final)
  expect(got[0]!.facts).toMatchObject({ reads: ['a'], sections: ['a · Lines 1 to 1 of 2'], paths: ['a'], changeState: 'undone', commands: ['test first · No confirmed result'], checks: [['Checks on #9', '2 test runs, 1 failed']] })
  expect(got[1]!.facts).toMatchObject({ reads: ['a'], sections: ['a · Lines 2 to 2 of 2'], paths: ['a', 'b'], changeState: 'done', failed: 2, refused: 2,
    commands: ['test next · Exit code 1', 'deploy · Declined'], checks: [['Checks on #9', '2 test runs, all well']] })
  expect(got[0]!.facts.sends.map(confirmed)).toEqual([true])
  expect(got[1]!.facts.sends.map(confirmed)).toEqual([false, false])
  expect(unconfirmedReply(first.steps, 'I opened the pull request.', false)).toBe(false)
  expect(unconfirmedReply(final.steps, 'I opened the pull request.', false)).toBe(true)
  expect(reports(all, true, true).map(p => p.m.id)).toEqual(['original'])
  expect(reports([final], true, false).map(p => p.m.id)).toEqual(['continued'])
  expect(reports([empty], true, false)).toEqual([])
})

test('different check observations and uncertain undo states are not collapsed into a net result', () => {
  const checks = [step('read_github', { part: 'checks', count: 2, waiting: 1 }), step('read_github', { part: 'checks', count: 2, failed: 1 })]
  const facts = report(record('checking', checks, edits('undoing', 'a')), true)
  expect(facts.checks).toEqual([['Main branch checks', '2 test runs, 1 still running'], ['Main branch checks', '2 test runs, 1 failed']])
  expect(facts.changeState).toBe('undoing')
  expect(facts.paths).toEqual(['a'])
  expect(report(record('missing-count', [step('read_github', { part: 'checks' })]), true).checks).toEqual([['Main branch checks', 'No confirmed result']])
})
