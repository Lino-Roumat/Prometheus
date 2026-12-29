import type { text } from '../text'

export type Kind = keyof typeof text.search.kinds
export type DateFilter = keyof typeof text.search.dates
export interface Filters { kind: Kind; project: string; date: DateFilter; from: string; to: string }
export interface Hit {
  kind: Exclude<Kind, 'all'>
  id: string
  chatId: string | null
  projectId: string | null
  messageId: string | null
  title: string
  excerpt: string
  updatedAt: number
  ref?: string
  archived?: boolean
}
export interface Page { revision: string; rows: Hit[] }

export const initial: Filters = { kind: 'all', project: '', date: 'any', from: '', to: '' }

/** Use calendar days on the device doing the search, including the entire last day. */
export function scopeFor({ kind, project, date, from, to }: Filters, now = new Date()) {
  const scope = { kind, projectId: project || null }
  const midnight = (day: Date, plus: number) => new Date(day.getFullYear(), day.getMonth(), day.getDate() + plus).getTime()
  if (date === 'range') return {
    ...scope,
    after: from ? midnight(new Date(from + 'T00:00:00'), 0) : null,
    before: to ? midnight(new Date(to + 'T00:00:00'), 1) : null,
  }
  const days = { any: 0, today: 1, week: 7, month: 30 }[date]
  return { ...scope, after: days ? midnight(now, 1 - days) : null, before: days ? midnight(now, 1) : null }
}

const fold = (s: string) => s.normalize('NFD').replace(/\p{M}/gu, '').toLowerCase()
const tokens = (s: string) => fold(s).match(/[\p{L}\p{N}]+/gu) ?? []

interface Made { id: string; chatId: string; inFiles?: string; title: string; archived: boolean; updatedAt: number; ref: string; content: string }

/** Keep only the newest version for each result. Build once per open search and revision,
 * never put the contents into navigation state. */
export function indexCreations(all: Made[]) {
  return all.map(({ content, ...meta }) => {
    const title = fold(meta.title)
    const body = fold(content)
    return { meta, content, title, body }
  })
}

export function matchCreations(index: ReturnType<typeof indexCreations>, words: string, scope: ReturnType<typeof scopeFor>, projects: Map<string, string | null>) {
  const terms = tokens(words)
  const hits: Hit[] = []
  if (!terms.length) return hits
  // Tokens contain letters and numbers only. Match whole words except for the final prefix.
  const patterns = terms.map((term, i) => new RegExp('(?:^|[^\\p{L}\\p{N}])(' + term + ')' + (i + 1 === terms.length ? '' : '(?![\\p{L}\\p{N}])'), 'u'))
  for (const { meta: { inFiles, ...meta }, content, title, body } of index) {
    const projectId = inFiles ?? projects.get(meta.chatId)
    if (projectId === undefined || (scope.projectId && scope.projectId !== projectId)) continue
    if (scope.after !== null && meta.updatedAt < scope.after || scope.before !== null && meta.updatedAt >= scope.before) continue
    let at = -1
    const matches = patterns.every((pattern) => {
      if (pattern.test(title)) return true
      const found = body.search(pattern)
      if (at < 0) at = found
      return found >= 0
    })
    if (!matches) continue
    const start = Math.max(0, at - 44)
    const excerpt = at < 0 ? '' : (start ? '…' : '') + content.slice(start, start + 148).trim() + (start + 148 < content.length ? '…' : '')
    hits.push({ ...meta, kind: 'creation', projectId, messageId: null, excerpt })
  }
  return hits.sort((a, b) => Number(!!a.excerpt) - Number(!!b.excerpt) || b.updatedAt - a.updatedAt).slice(0, 40)
}

/** Put exact titles first. Preserve full-text relevance within the remaining matches. */
export function ranked(rows: Hit[], words: string) {
  const query = fold(words.trim())
  const weight = (hit: Hit) => {
    const title = fold(hit.title)
    if (hit.kind === 'message' || hit.kind === 'note') return 0
    return title === query ? 3 : title.startsWith(query) ? 2 : title.includes(query) ? 1 : 0
  }
  return [...rows].sort((a, b) => weight(b) - weight(a))
}
