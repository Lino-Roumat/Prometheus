// The evidence saved with an answer. A successful lookup can report failed checks.
import { field, value } from '../steps/field'
import { text } from '../text'
import type { Message, Problem, Step } from '../types'

const t = text.github.work
const number = (s: Step, key: string) => Number(value(s, key) ?? 0)
export function confirmed(s: Step) {
  const url = field(s, 'url')
  if (s.state !== 'done' || value(s, 'sent') !== true || !url) return false
  if (s.tool !== 'open_pull_request' && s.tool !== 'merge_pull_request') return true
  const n = number(s, 'number')
  const repo = field(s, 'repo')
  return !!repo && Number.isSafeInteger(n) && n > 0 && url.toLowerCase() === `https://github.com/${repo}/pull/${n}`.toLowerCase()
}

// Keep unsupported first-person claims separate from receipts, even if the model skipped the tool.
export function claimsSend(body: string) {
  const claim = /^(?:i(?:'ve| have)? (?:successfully )?(?:opened|sent|created|submitted) (?:a |the )?(?:pr|pull request)\b|(?:the )?(?:pr|pull request)(?: #\d+)? (?:has been |was )?(?:successfully )?(?:created|sent|opened|submitted)\b|j['’]ai (?:créé|ouvert|envoyé)e? (?:la|une) (?:pr|pull request)\b)/i
  return body.split('\n').some((line) => claim.test(line.replace(/^[\s*#✅-]+/, '')))
}

/** Keep an unsupported PR claim behind the same disclosure in the body and in
 * question-card history. A still-open tool isn't a completed delivery. */
export function unconfirmedReply(steps: Step[], answer: string, live: boolean) {
  const send = steps.findLast(s => s.tool === 'open_pull_request')
  return send ? !confirmed(send) && !['asking', 'waiting', 'running'].includes(send.state) : !live && claimsSend(answer)
}

export function delivery(s: Step) {
  const code = (value(s, 'problem') as Problem | undefined)?.code
  if (s.state === 'asking') return t.approval
  if (s.state === 'refused') return t.declined
  if (code === 'github_pushed' || code === 'github_half' || code === 'github_unconfirmed') return text.github.steps.pushed
  if (confirmed(s)) return (value(s, 'recovered') ? t.recovered : t.confirmed)(number(s, 'number'))
  return t.unconfirmed
}

function check(s: Step) {
  const n = number(s, 'number')
  const where = n ? t.pull(n) : t.main
  if (s.state !== 'done') return [where, t.unknown]
  return [where, text.github.steps.tests(number(s, 'count'), number(s, 'failed'), number(s, 'waiting'), number(s, 'incomplete'))]
}

export function report(m: Message) {
  const reads = new Set<string>()
  const checks = new Map<number, string[]>()
  const sections = new Set<string>()
  const runs: Step[] = []
  const exits = new Map<number, number>()
  let send: Step | undefined
  let failed = 0
  let calls = 0
  for (const s of m.steps) {
    if (s.tool === 'max') continue
    calls++
    if (s.state === 'failed' || s.state === 'stopped' || value(s, 'incomplete') === true) failed++
    if (s.tool === 'read_file' && s.state === 'done') {
      const path = field(s, 'path')
      const [from, to, of] = ['from', 'to', 'of'].map((key) => number(s, key))
      // Older saved steps have line ranges but no byte count.
      if (!from || !to || !of || value(s, 'bytes') === 0) continue
      if (path) reads.add(path)
      if (path && from && to && of && (from > 1 || to < of)) sections.add(`${path} · ${text.agent.steps.readPart(from, to, of)}`)
    }
    if (s.tool === 'run' && field(s, 'command')) runs.push(s)
    if (s.tool === 'check_program' || s.tool === 'stop_program') {
      const id = value(s, 'program')
      const code = value(s, 'code')
      if (typeof id === 'number' && typeof code === 'number') exits.set(id, code)
    }
    if (s.tool === 'read_github' && field(s, 'part') === 'checks') checks.set(number(s, 'number'), check(s))
    if (s.tool === 'open_pull_request') send = s
  }
  const commands = runs.map((s) => {
    const code = value(s, 'code') ?? exits.get(value(s, 'program') as number)
    return t.command(field(s, 'command')!, s.state === 'refused' ? t.declinedRun : typeof code === 'number' ? t.exit(code) : t.unknown)
  })
  const changes = m.changes
  const paths = changes?.changes.map((c) => c.path).filter((p) => p !== '.git' && !p.startsWith('.git/')) ?? []
  return { reads: [...reads], sections: [...sections], checks: [...checks.values()], commands, calls, failed, paths, undone: changes?.state === 'undone', send }
}
