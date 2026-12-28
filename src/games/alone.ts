// A page as one file that runs anywhere, also without internet. In Prometheus the app brings the libraries a page counts
// on, and outside nobody would.

import { withLibraries } from '../panel/libraries'

const MARK = /<script library="([a-z\d-]+)"><\/script>/g
/** These stand by themselves. The others put themselves into something the preview has. */
const FREE = new Set(['phaser', 'game-kit', 'ready-sprites', 'ready-sounds'])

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
export const whole = async (page: string): Promise<string> => (/"(?:game-kit|ready-\w+)"/.test(withLibraries(page).marks) ? alone(page) : page)

/** What a page still fetches from somewhere: sites on the internet, and files that would have to lie beside it. */
export function fetched(page: string): { sites: string[]; files: string[] } {
  const { html } = withLibraries(page)
  const all = [
    ...html.matchAll(/<(?:script|img|audio|video|source|iframe)\b[^>]*?\bsrc\s*=\s*["']?([^"'\s>]+)/gi),
    ...html.matchAll(/<link\b[^>]*?\bhref\s*=\s*["']?([^"'\s>]+)/gi),
    ...html.matchAll(/\burl\(\s*["']?([^"')\s]+)/gi),
    ...html.matchAll(/\.src\s*=\s*["'`]([^"'`\s]+)/g),
    ...html.matchAll(/\b(?:fetch|import|Audio|load\.\w+)\(\s*(?:["'`][\w -]*["'`]\s*,\s*)?["'`]([^"'`\s]+\.\w+[^"'`\s]*|https?:[^"'`\s]+)["'`]/g),
  ].map((m) => m[1]!).filter((a) => !/^(?:data|blob|about|javascript|mailto):|^#|\$\{/i.test(a))
  const sites = all.filter((a) => /^(?:https?:)?\/\//i.test(a)).map((a) => new URL(a, 'https://x').hostname.replace(/^www\./, ''))
  return { sites: [...new Set(sites)], files: [...new Set(all.filter((a) => !/^(?:https?:)?\/\//i.test(a)))] }
}

/** It can be played with a finger. A game of the kit has buttons for that. */
export const forFingers = (page: string) => /\bmakeGame\s*\(|\btouch(?:start|end|move)\b|\bpointer(?:down|up|move)\b|\.input\.on\(/.test(page) || !/\bkey(?:down|up|press)\b/i.test(page)
