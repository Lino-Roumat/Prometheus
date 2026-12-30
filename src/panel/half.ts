// What can be shown of a page that is still being written. A half of a script only makes mistakes, so nothing of it runs
// before the page is done: until then it is drawn, one finished part after the other.

import type { Item } from './items'
import { knownAt, withLibraries } from './libraries'
import { isComponent, isSvg, withKept, writtenPage, type Page } from './page'
import draws from './draws.js?raw'

const TAG = /<\/?[a-z!](?:"[^"]*"|'[^']*'|[^>"'])*>/iy
const SRC = /\ssrc\s*=\s*["']?([^"'\s>]+)/i
/** What a page has to show, besides words. */
const SEEN = /<(?:img|input|button|select|textarea|hr|progress|meter|path|circle|rect|ellipse|line|polyline|polygon|use)\b/i

/** All parts that are written to their end, without the scripts. `open` when it breaks off within one. */
export function readyParts(content: string): { html: string; open: boolean } {
  let html = ''
  let from = 0
  const till = (sign: RegExp, at: number) => {
    sign.lastIndex = at
    return sign.exec(content) ? sign.lastIndex : -1
  }
  for (let at = content.indexOf('<'); at >= 0; at = content.indexOf('<', at)) {
    if ('<!--'.startsWith(content.slice(at, at + 4))) {
      const end = at + 4 <= content.length ? till(/-->/g, at + 4) : -1
      if (end < 0) return { html, open: true }
      html += content.slice(from, at)
      from = at = end
      continue
    }
    if (!/^<(?:\/?[a-z!]|\/?$)/i.test(content.slice(at, at + 3))) {
      at++
      continue
    }
    const tag = till(TAG, at)
    if (tag < 0) return { html, open: true }
    const open = content.slice(at, tag)
    const whole = /^<(script|style|title|textarea)\b/i.exec(open)?.[1]?.toLowerCase()
    const end = whole ? till(new RegExp(`</${whole}\\s*>`, 'gi'), tag) : tag
    if (end < 0) return { html, open: true }
    // the one script that only gives a page its looks
    const looks = whole !== 'script' || knownAt(SRC.exec(open)?.[1] ?? '')?.load.includes('tailwind')
    html += content.slice(from, looks ? end : at)
    from = at = end
  }
  return { html, open: false }
}

const shows = (html: string) => {
  const body = html.replace(/<head\b[\s\S]*?(?:<\/head\s*>|(?=<body\b)|$)/i, '').replace(/<(style|script|title)\b[\s\S]*?<\/\1\s*>/gi, '')
  return SEEN.test(body) || !!body.replace(/<[^>]*>/g, '').trim()
}

/** Only pages and drawings have parts that can be seen alone. */
const hasParts = (item: Item) => item.kind === 'web' && !isComponent(item)

/** The page as far as it can be drawn. Null while there is nothing to see. */
export function halfPage(items: Item[], item: Item, version: number): Page | null {
  if (!hasParts(item)) return null
  const v = item.versions[version]!
  const { html } = readyParts(v.content)
  if (!shows(html)) return null
  const middle = isSvg(item, v.content) ? '<style>body{margin:0;min-height:100vh;display:grid;place-items:center}svg{max-width:100%;max-height:100vh}</style>' : ''
  const half = { ...item, versions: item.versions.with(version, { ...v, content: html }) }
  return { ...withLibraries(middle + writtenPage(items, half, version)), lines: '' }
}

/** An answer was stopped in the middle of this page. A small model that only forgot the last marks around it wrote it
 *  to its end. */
export function breaksOff(item: Item, content: string): boolean {
  if (!hasParts(item)) return false
  if (isSvg(item, content)) return !/<\/svg\s*>\s*$/i.test(content)
  return readyParts(content).open || (/<(?:html|body)[\s>]/i.test(content) && !/<\/(?:html|body)\s*>/i.test(content))
}

/** The page that draws it, before anything of it is there. */
export const emptyPage = (marks: string) => withKept({ marks, html: `<script>${draws}</script><body>` }, {})
