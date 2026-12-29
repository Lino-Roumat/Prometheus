import { expect, test } from 'vitest'
import type { Message } from '../types'
import { breaksOff, halfPage, readyParts } from './half'
import { findItems } from './items'

const PAGE = `<!doctype html>
<html lang="en"><head><title>Boats</title><style>p > b { color: red }</style>
<script src="https://cdn.tailwindcss.com"></script><script>const a = '<p>'; go(</script></head>
<body><!-- a > b --><h1 title="1 > 0">Boats</h1><p>Two < three</p><button onclick="go()">Go</button>
<script>document.body.append('x')</script></body></html>`
const items = (content: string, language = 'html') => findItems([{ id: 'a', role: 'assistant', steps: [], body: `\`\`\`${language}\n${content}` } as unknown as Message], 'a').items
const half = (content: string, language?: string) => {
  const all = items(content, language)
  return halfPage(all, all[0]!, 0)
}

test('only parts that are written to their end are taken, and no scripts', () => {
  expect(readyParts('<h1>Boats</h1><p>Two').html).toBe('<h1>Boats</h1><p>')
  expect(readyParts('<h1>Boats</h1><p class="a')).toEqual({ html: '<h1>Boats</h1>', open: true })
  expect(readyParts('<p>1</p><style>p { color')).toEqual({ html: '<p>1</p>', open: true })
  expect(readyParts('<p>1</p><script>if (a < b) x("</p>")')).toEqual({ html: '<p>1</p>', open: true })
  expect(readyParts('<p>1</p><!-- a > b')).toEqual({ html: '<p>1</p>', open: true })
  expect(readyParts('<p>1</p><script>a()</script><p>2</p>')).toEqual({ html: '<p>1</p><p>2</p>', open: false })
})

test('wherever it breaks off, nothing of a script and no half of a tag is left', () => {
  for (let n = 0; n <= PAGE.length; n++) {
    const { html } = readyParts(PAGE.slice(0, n))
    expect(html, `${n}`).not.toMatch(/go\(<|append|const a/)
    expect(html.trimEnd().at(-1) ?? '>', `${n}`).toBe('>')
  }
})

test('nothing is drawn before there is something to see', () => {
  expect(half(PAGE.slice(0, PAGE.indexOf('<h1')))).toBeNull()
  expect(half('<!doctype html><title>Game</title><body><canvas id="c"></canvas><script>let a = 1')).toBeNull()
  const page = half(PAGE.slice(0, PAGE.indexOf('<button')))!
  expect(page.html).toContain('Boats</h1>')
  expect(page.marks).toBe('<script library="tailwind"></script>')
  expect(half('<svg viewBox="0 0 9 9"><circle r="2"/><path d="M', 'svg')!.html).toMatch(/<circle r="2"\/>$/)
  // these need all of it
  expect(half('graph TD\nA-->B\n', 'mermaid')).toBeNull()
  expect(half('export default function App() {\n  return <p>Hi</p>\n', 'jsx app.jsx')).toBeNull()
})

test('a page that was stopped is told from one whose last marks were forgotten', () => {
  const [item] = items(PAGE)
  expect(breaksOff(item!, PAGE)).toBe(false)
  expect(breaksOff(item!, PAGE.slice(0, -20))).toBe(true)
  expect(breaksOff(item!, PAGE.slice(0, PAGE.indexOf('<button')))).toBe(true)
  expect(breaksOff(item!, '<h1>Hi</h1><script>a()</script>')).toBe(false)
  expect(breaksOff(item!, '<h1>Hi</h1><script>a(')).toBe(true)
})
