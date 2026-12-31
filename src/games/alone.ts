// Bundle the libraries a page needs. In Prometheus the app brings the libraries a page counts
// on, and outside nobody would.

import { pieces, withLibraries } from '../panel/libraries'

const MARK = /<script library="([a-z\d-]+)"><\/script>/g
/** These stand by themselves. The others put themselves into something the preview has. */
const FREE = new Set([...pieces, 'phaser', 'game-kit', 'ready-sprites', 'ready-sounds', 'touch-keys'])

async function library(name: string): Promise<string> {
  const answer = await fetch(`/libraries/${name}.js`)
  if (!answer.ok) throw new Error(`${name}: ${answer.status}`)
  return `<script>${await answer.text()}</script>`
}

/** At the beginning of its head, wherever a model began the page. */
function inHead(page: string, words: string): string {
  const start = /<head(?:\s[^>]*)?>/i.exec(page) ?? /<html(?:\s[^>]*)?>/i.exec(page) ?? /^\s*<!doctype[^>]*>/i.exec(page)
  const at = start ? start.index + start[0].length : 0
  const all = `${page.slice(0, at)}\n${words}\n${page.slice(at)}`
  return /^\s*<!doctype/i.test(all) ? all : `<!doctype html>${all}`
}
const escaped = (words: string) => words.replace(/&/g, '&amp;').replace(/</g, '&lt;')

/** The page with all it counts on inside. What a browser wants to know of a page is added when it is missing: without
 *  the letters it is written in, every sign such as ❤ would be broken outside. */
export async function alone(page: string, { title = '', icon = '' } = {}): Promise<string> {
  const { marks, html } = withLibraries(page)
  const names = [...marks.matchAll(MARK)].map((m) => m[1]!)
  const files = new Map(await Promise.all(names.map(async (n) => [n, await library(n)] as const)))
  const head = [
    /<meta\b[^>]*\bcharset\b/i.test(html) ? '' : '<meta charset="utf-8">',
    /<meta\b[^>]*\bviewport\b/i.test(html) ? '' : '<meta name="viewport" content="width=device-width, initial-scale=1">',
    /<title\b/i.test(html) || !title ? '' : `<title>${escaped(title)}</title>`,
    /<link\b[^>]*\brel\s*=\s*["']?(?:shortcut )?icon/i.test(html) || !icon ? '' : `<link rel="icon" href="${icon}">`,
    names.every((n) => FREE.has(n)) ? '' : '<script>window.__prometheus = { libraries: {}, alone: true }</script>',
    marks.replace(MARK, (_, name: string) => files.get(name)!),
  ].filter((part) => part)
  return head.length ? inHead(html, head.join('\n')) : html
}

/** The page as it is saved: only what nobody else would bring is put in. Any other page stays as it was written. */
export const whole = async (page: string): Promise<string> => (/"(?:game-\w+|ready-\w+|touch-keys)"/.test(withLibraries(page).marks) ? alone(page) : page)

/** What a page still fetches from somewhere: sites on the internet, and files that would have to lie beside it. */
export function fetched(page: string): { sites: string[]; files: string[] } {
  const modules: string[] = []
  const { html } = withLibraries(page, (address) => modules.push(address))
  const candidates: string[] = []
  for (const [tag] of html.matchAll(/<(?:img|source|link)\b[^>]*>/gi)) {
    const set = /\s(?:image)?srcset\s*=\s*(?:"([^"]*)"|'([^']*)'|([^\s>]+))/i.exec(tag)
    if (!set) continue
    // A data URL can contain commas. Read through the first space, then skip the descriptor.
    const value = set[1] ?? set[2] ?? set[3] ?? ''
    let rest = value
    while (rest) {
      const match = /^[\s,]*([^\s,]\S*)/.exec(rest)
      if (!match) break
      const url = match[1]!
      candidates.push(url.replace(/,+$/, ''))
      rest = rest.slice(match[0].length)
      if (!url.endsWith(',')) rest = rest.slice((rest.indexOf(',') + 1) || rest.length)
    }
  }
  const attributes = [...html.matchAll(/<(?:script|img|audio|video|source|iframe|link)\b[^>]*?\s(?:src|href)\s*=\s*(?:"([^"]*)"|'([^']*)'|([^\s>]+))/gi)]
    .map(([, double, single, bare]) => double ?? single ?? bare ?? '')
  const references = [
    ...html.matchAll(/\burl\(\s*["']?([^"')\s]+)/gi),
    ...html.matchAll(/\.src\s*=\s*["'`]([^"'`\s]+)/g),
    ...html.matchAll(/\bimport\s*\(\s*`([^`]+)`/g),
    ...html.matchAll(/\b(?:fetch|Audio|load\.\w+)\(\s*(?:["'`][\w -]*["'`]\s*,\s*)?["'`]([^"'`\s]+\.\w+[^"'`\s]*|https?:[^"'`\s]+)["'`]/g),
  ].map((m) => m[1]!)
  const all = attributes.concat(references, candidates, modules).map((a) => a.trim()).filter((a) => !/^(?:data|blob|about|javascript|mailto):|^#|\$\{/i.test(a))
  const sites = new Set<string>(), files = new Set<string>()
  for (const address of all) {
    if (/^(?:https?:|\/\/)/i.test(address)) {
      try {
        sites.add(new URL(address.startsWith('//') ? 'https:' + address : address).hostname.replace(/^www\./, ''))
        continue
      } catch {
        // Keep malformed references visible without breaking the share dialog.
      }
    }
    if (address) files.add(address)
  }
  return { sites: [...sites], files: [...files] }
}
