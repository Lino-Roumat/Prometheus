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

function check(s: Step): [string, string] {
  const n = number(s, 'number')
  const where = n ? t.pull(n) : t.main
  const count = value(s, 'count')
  if (s.state !== 'done' || typeof count !== 'number' || !Number.isSafeInteger(count) || count < 0) return [where, t.unknown]
  return [where, text.github.steps.tests(count, number(s, 'failed'), number(s, 'waiting'), number(s, 'incomplete'))]
}

// These are the six tools of a linked repository (core/src/github/tools.rs),
// plus the three repository-management tools in keeper.rs. The folder tools
// belong to a repository only when the project is linked or that record has
// saved evidence of the linked tools. Planning, questions and other chat tools
// do not become repository work merely because the chat is in that project.
const LINKED = new Set(['list_github', 'read_github', 'get_latest', 'open_pull_request', 'comment_on_github', 'merge_pull_request'])
const REPOSITORIES = new Set(['list_repositories', 'create_repository', 'change_repository'])
const FOLDER = new Set(['list_files', 'read_file', 'find_text', 'edit_file', 'write_file', 'delete', 'unpack_zip', 'run', 'check_program', 'stop_program', 'try_page', 'show_app'])

export function report(m: Message, linked: boolean) {
  const folder = linked || m.steps.some(s => LINKED.has(s.tool) && (s.state === 'done' || !!field(s, 'repo')))
  const reads = new Set<string>()
  const checks: [string, string][] = []
  const sections = new Set<string>()
  const runs: Step[] = []
  const exits = new Map<number, number>()
  const sends: Step[] = []
  let failed = 0
  let refused = 0
  let calls = 0
  for (const s of m.steps) {
    if (!LINKED.has(s.tool) && !REPOSITORIES.has(s.tool) && !(folder && FOLDER.has(s.tool))) continue
    calls++
    if (s.state === 'failed' || s.state === 'stopped' || value(s, 'incomplete') === true) failed++
    if (s.state === 'refused') refused++
    if (s.tool === 'read_file' && s.state === 'done') {
      const path = field(s, 'path')
      const [from, to, of] = ['from', 'to', 'of'].map(key => number(s, key)) as [number, number, number]
      // Older saved steps have line ranges but no byte count.
      const bytes = value(s, 'bytes')
      if (!from || ![from, to, of].every(Number.isSafeInteger) || from < 1 || to < from || of < to || (bytes != null && (typeof bytes !== 'number' || bytes <= 0))) continue
      if (path) reads.add(path)
      if (path && (from > 1 || to < of)) sections.add(`${path} · ${text.agent.steps.readPart(from, to, of)}`)
    }
    if (s.tool === 'run' && field(s, 'command')) runs.push(s)
    if (s.tool === 'check_program' || s.tool === 'stop_program') {
      const id = value(s, 'program')
      const code = value(s, 'code')
      if (typeof id === 'number' && typeof code === 'number') exits.set(id, code)
    }
    if (s.tool === 'read_github' && field(s, 'part') === 'checks') {
      const result = check(s)
      if (!checks.some(([target, words]) => target === result[0] && words === result[1])) checks.push(result)
    }
    if (s.tool === 'open_pull_request') sends.push(s)
  }
  // Program numbers restart in every answer. Never match an exit from a later
  // question continuation to a command in an earlier saved record.
  const commands = runs.map((s) => {
    const code = value(s, 'code') ?? exits.get(value(s, 'program') as number)
    return t.command(field(s, 'command')!, s.state === 'refused' ? t.declinedRun : typeof code === 'number' ? t.exit(code) : t.unknown)
  })
  const changes = folder ? m.changes : null
  const paths = [...new Set(changes?.changes.map((c) => c.path).filter((p) => p !== '.git' && !p.startsWith('.git/')) ?? [])]
  return { reads: [...reads], sections: [...sections], checks, commands, calls, failed, refused, paths, changeState: changes?.state, sends }
}

// The saved records don't change while a continuation streams. Keep each
// record's evidence separate, and never sum paths as though they were net edits.
const cached = new WeakMap<Message, { linked: boolean; facts: ReturnType<typeof report> }>()
export function reports(records: readonly Message[], linked: boolean, live: boolean) {
  return records.slice(0, live ? -1 : undefined).flatMap((m, i) => {
    let found = cached.get(m)
    if (found?.linked !== linked) {
      found = { linked, facts: report(m, linked) }
      cached.set(m, found)
    }
    const facts = found.facts
    return facts.calls || facts.paths.length ? [{ m, part: i + 1, facts }] : []
  })
}
