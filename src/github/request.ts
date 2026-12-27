import type { RepoOffer } from './types'

// Only suggest destinations from the signed-in account. Never fetch user-supplied URLs.
// Only the request outside pasted code describes what the person wants to open.
const prose = (words: string) => words.replace(/```[\s\S]*?(?:```|$)|~~~[\s\S]*?(?:~~~|$)/g, ' ')

export function repositoryRequest(input: string) {
  const words = prose(input)
  if (/^\s*(?:Use:|\/)/i.test(words)) return false
  return /(?:^|[\s(<])(?:https:\/\/)?github\.com\/[\w.-]+\/[\w.-]+/i.test(words)
    || /\b(?:open|work on|audit|review|inspect|clone|download|ouvre|travaille sur|audite)\b/i.test(words)
      && /\b(?:github|repo|repository|dépôt)\b|(?:^|\s)[\w-]+\/[\w.-]+(?=\s|$|[?!,])/i.test(words)
}

export function matches(words: string, repos: RepoOffer[]) {
  const clean = prose(words).toLowerCase()
  const url = clean.match(/(?:^|[\s(<])(?:https:\/\/)?github\.com\/([\w.-]+\/[\w.-]+)/)
  const names = (url ? [url[1]!] : clean.match(/[\w.-]+(?:\/[\w.-]+)?/g) ?? [])
    .map((n) => n.replace(/\.+$/, '').replace(/\.git$/, ''))
  const exact = repos.filter((r) => names.includes(r.name.toLowerCase()))
  if (url || exact.length) return exact
  return repos.filter((r) => names.includes(r.name.toLowerCase().split('/')[1]!))
}
