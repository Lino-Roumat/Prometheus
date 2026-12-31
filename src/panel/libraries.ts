import { games } from '../text/games'

// The libraries that come with Prometheus, for pages that count on them. A sealed page can't fetch anything, but models
// write the usual addresses of these from habit. Whatever address or name a page uses, it gets the copy from
// libraries/, which the app puts in as it hands out the page (core/src/preview.rs).

interface Known {
  /** Files in libraries/, in the order they need each other. */
  load: string[]
  /** Under which name a page that imports it finds it there. */
  is: string
}
const REACT = { load: ['react'], is: 'react' }
const AWESOME = { load: ['fontawesome'], is: 'fontawesome' }
const SPRITES = { load: ['ready-sprites'], is: 'ready-sprites' }
/** Ready sounds and music, in the same way. */
const SOUNDS = { load: ['ready-sounds'], is: 'ready-sounds' }
/** Buttons on a touch screen, for games that listen to keys. */
const TOUCH = { load: ['touch-keys'], is: 'touch-keys' }
export const pieces = ['map', 'turns', 'fight', 'deck', 'items', 'story', 'save'].map((name) => `game-${name}`)
const KNOWN: Record<string, Known> = {
  react: REACT,
  'react-dom': { load: ['react'], is: 'react-dom' },
  'react/jsx-runtime': { load: ['react'], is: 'react/jsx-runtime' },
  '@babel/standalone': { load: ['react', 'jsx'], is: 'react' },
  'babel-standalone': { load: ['react', 'jsx'], is: 'react' },
  recharts: { load: ['react', 'recharts'], is: 'recharts' },
  'lucide-react': { load: ['react', 'lucide-react'], is: 'lucide-react' },
  lucide: { load: ['lucide'], is: 'lucide' },
  three: { load: ['three'], is: 'three' },
  'three.js': { load: ['three'], is: 'three' },
  phaser: { load: ['phaser'], is: 'phaser' },
  'ready-sprites': SPRITES,
  'ready-sprites.js': SPRITES,
  'ready-sounds': SOUNDS,
  'ready-sounds.js': SOUNDS,
  'touch-keys': TOUCH,
  'touch-keys.js': TOUCH,
  'chart.js': { load: ['chart'], is: 'chart' },
  d3: { load: ['d3'], is: 'd3' },
  mermaid: { load: ['mermaid'], is: 'mermaid' },
  marked: { load: ['marked'], is: 'marked' },
  tailwindcss: { load: ['tailwind'], is: 'tailwind' },
  '@tailwindcss/browser': { load: ['tailwind'], is: 'tailwind' },
  'font-awesome': AWESOME,
  '@fortawesome/fontawesome-free': AWESOME,
}
const ORDER = ['react', 'recharts', 'lucide-react', 'lucide', 'three', 'phaser', ...pieces, 'ready-sprites', 'ready-sounds', 'touch-keys', 'chart', 'd3', 'mermaid', 'marked', 'fontawesome', 'tailwind', 'jsx']

/** The library behind an address on the internet or a name in an import. */
export function knownAt(address: string): Known | null {
  const at = address.trim().replace(/[?#].*$/, '').replace(/^(?:\.?\/)?(?=(?:ready-sprites|ready-sounds|touch-keys)\.js$)/, '')
  const piece = /^(?:\.\/)*(?:[\w-]+\/)*(game-[a-z]+)\.js$/i.exec(at)?.[1]?.toLowerCase()
  if (piece && pieces.includes(piece)) return { is: piece, load: [piece] }
  if (/^[./]/.test(at) && !at.startsWith('//')) return null
  const web = /^(?:https?:)?\/\/([^/]+)\/?(.*)$/i.exec(at)
  if (!web) return byName(at)
  const [, host = '', path = ''] = web
  if (/^cdn\.tailwindcss\.com$/i.test(host)) return KNOWN.tailwindcss!
  if (/^d3js\.org$/i.test(host)) return KNOWN.d3!
  if (/fontawesome\.com$/i.test(host)) return AWESOME
  if (!/unpkg|jsdelivr|cdnjs|esm\.|skypack|jspm|googleapis|bootcdn|staticfile|code\.jquery/i.test(host)) return null
  return byName(path.replace(/^(?:ajax\/libs\/|npm[:/]|gh\/|pin\/|stable\/|v\d+\/)+/i, ''))
}

function byName(path: string): Known | null {
  const [first = '', second = '', ...rest] = path.split('/')
  const scoped = first.startsWith('@')
  const name = (scoped ? `${first}/${second}` : first).replace(/(.)@.*$/, '$1').toLowerCase()
  const inside = scoped ? rest.join('/') : [second, ...rest].join('/')
  if (name === 'react' && /^(?:.*\/)?jsx(?:-dev)?-runtime(?:\.js)?$/.test(inside)) return KNOWN['react/jsx-runtime']!
  // d3 also comes in many small parts, and all of them are in the whole
  if (/^d3-[a-z-]+$/.test(name)) return KNOWN.d3!
  return Object.hasOwn(KNOWN, name) ? KNOWN[name]! : null
}

interface Import { from: string; names: string[] }
const IMPORT = /(?:^|[;\n}])\s*(?:import|export)\b\s*([\w$*\s{},]*?)\s*(?:\bfrom\s*)?["']([^"'\n]+)["']|\bimport\s*\(\s*["']([^"'\n]+)["']\s*\)/g
/** What a script imports, and which names it takes from there. */
export function importsOf(code: string): Import[] {
  return [...code.matchAll(IMPORT)].map(([, what = '', from, later]) => ({
    from: (from ?? later)!,
    names: (/\{([^}]*)\}/.exec(what)?.[1] ?? '').split(',').map((n) => n.trim().replace(/^type\s+/, '').split(/\s+as\s+/)[0]!.trim()).filter(Boolean),
  }))
}

const STYLES = /\.css$/i
/** A React component that needs nothing except what comes with Prometheus, so it can be shown. */
export function isComponent(code: string, closed: boolean): boolean {
  if (importsOf(code).some((i) => !knownAt(i.from) && !STYLES.test(i.from))) return false
  return !closed || /^\s*export\s+default\b|\bas\s+default\b|\b(?:createRoot|ReactDOM\.render)\s*\(/m.test(code)
}

const attribute = (tag: string, name: string) => new RegExp(`\\s${name}\\s*=\\s*(?:"([^"]*)"|'([^']*)'|([^\\s>]+))`, 'i').exec(tag)?.slice(1).find((v) => v !== undefined) ?? null
/** Taken out, with its lines left behind, so the lines of the page keep their numbers. */
const gone = (tag: string) => tag.replace(/[^\n]+/g, '')
/** Letters from Google. A page looks fine without them, so nobody needs to hear that they are missing. */
const FONTS = /^(?:https?:)?\/\/fonts\.(?:googleapis|gstatic|bunny)\b/i
const RUNS = /^(?:module|text\/(?:babel|jsx|component))$/i
/** Light was counted in another way before this version of Three.js. */
const NEW_LIGHT = 155

const own = (name: string) => new RegExp(`\\b(?:function|const|let|var|class)\\s+${name}\\b`)
/** It draws ready pictures. They are brought also without the line that asks for them, because a small model that was told
 *  to add this line wrote it over the beginning of its script. */
export const drawsSprites = (page: string) => /(?<![.\w$])sprite(?:\.(?:url|walk|make|instead))?\(\s*["'`{]/.test(page) && !own('sprite').test(page)
/** The same for ready sounds and music. */
export const makesSounds = (page: string) =>
  /(?<![.\w$])ready(?:Sound|Music)\(/.test(page) || ['sound', 'music'].some((what) => new RegExp(`(?<![.\\w$])${what}(?:\\.make)?\\(\\s*["'\`]`).test(page) && !own(what).test(page))

export const touchesKeys = (page: string) => /(?<![.\w$])touchKeys\(/.test(page) && !own('touchKeys').test(page)

/** The page without the addresses of libraries, and the marks in front of it that bring them in. */
export function withLibraries(html: string, missing?: (address: string) => void): { marks: string; html: string } {
  // Render a notice instead of running any part of an obsolete page. The source stays in its version.
  const scripts = html.replace(/<!--[\s\S]*?-->/g, '').match(/<script\b[^>]*>[\s\S]*?<\/script\s*>/gi) ?? []
  if (scripts.some(tag => /(?:^|\/)game-kit(?:\.js)?(?:[?#]|$)/i.test(attribute(tag.split('>')[0]!, 'src') ?? '') ||
      (/(?<![.\w$])makeGame\s*\(\s*\{/.test(tag) && !own('makeGame').test(html)))) {
    return { marks: '', html: `<style>body{color-scheme:light dark;font:16px/1.5 system-ui;padding:2rem}</style><p>${games.retired}</p>` }
  }
  const load = new Set<string>()
  const wanted: Record<string, { is: string; names: string[] }> = {}
  let named: Record<string, string> = {}
  let three = Infinity
  const take = (address: string): Known | null => {
    const known = knownAt(address)
    known?.load.forEach((l) => load.add(l))
    const version = /\bthree(?:\.js)?[@/](?:r|0\.)(\d+)/i.exec(address)?.[1]
    if (version) three = Number(version)
    return known
  }
  const read = (code: string) => {
    for (const { from, names } of importsOf(code)) {
      const folder = Object.keys(named).filter((n) => n.endsWith('/') && from.startsWith(n)).sort((a, b) => b.length - a.length)[0]
      const mapped = Object.hasOwn(named, from) ? named[from] : folder ? named[folder] + from.slice(folder.length) : from
      const address = typeof mapped === 'string' ? mapped : from
      const known = take(address) ?? take(from)
      if (known) (wanted[from] ??= { is: known.is, names: [] }).names.push(...names)
      else missing?.(address)
    }
  }
  html = html.replace(/<script\b[^>]*\btype\s*=\s*["']?importmap["']?[^>]*>([\s\S]*?)<\/script\s*>/gi, (tag, map: string) => {
    try {
      named = { ...named, ...JSON.parse(map).imports }
    } catch {
      // a broken one would not have worked anywhere
    }
    return gone(tag)
  })
  let jsx = false
  html = html.replace(/<!--[\s\S]*?-->|(<script\b[^>]*>)([\s\S]*?)<\/script\s*>/gi, (tag, open: string, code: string) => {
    if (!open) return tag
    const src = attribute(open, 'src')
    if (src) return take(src) ? gone(tag) : tag
    const type = attribute(open, 'type') ?? ''
    if (RUNS.test(type)) read(code)
    if (/^text\//i.test(type) && RUNS.test(type)) jsx = true
    return tag
  })
  html = html.replace(/<link\b[^>]*>/gi, (tag) => {
    const href = attribute(tag, 'href') ?? ''
    if (FONTS.test(href)) return gone(tag)
    return /\brel\s*=\s*["']?(?:stylesheet|preload|preconnect|dns-prefetch)/i.test(tag) && take(href) ? gone(tag) : tag
  })
  html = html.replace(/@import\s+(?:url\(\s*)?["']?(?:https?:)?\/\/fonts\.[^;"']+["']?\s*\)?\s*;/gi, gone)
  if (jsx) ['react', 'jsx'].forEach((l) => load.add(l))
  if (drawsSprites(html)) load.add('ready-sprites')
  if (makesSounds(html)) load.add('ready-sounds')
  if (touchesKeys(html)) load.add('touch-keys')

  const files = ORDER.filter((l) => load.has(l)).map((l) => `<script library="${l}"></script>`)
  if (three < NEW_LIGHT) files.push('<script>__prometheus.oldThree()</script>')
  if (Object.keys(wanted).length) files.push('<script library="modules"></script>', `<script>__prometheus.link(${JSON.stringify(wanted).replace(/</g, '\\u003c')})</script>`)
  return { marks: files.join(''), html }
}

const UTILITIES = /className\s*=\s*[{"'`][^>]*?\b(?:flex|grid|rounded|min-h-screen|max-w-\w+|(?:p|m|w|h|gap)[xytblr]?-\d+|text-(?:xs|sm|lg|\dxl|center)|bg-[a-z]+-\d+)\b/

/** A page around a component that came alone. */
export function componentPage(code: string): string {
  const own = code.replace(/^[ \t]*import\s+["'][^"'\n]+\.css["'];?/gm, '').replace(/<\/script/gi, '<\\/script')
  const tailwind = UTILITIES.test(code) ? '<script src="https://cdn.tailwindcss.com"></script>' : '<style>body{font:16px/1.5 system-ui,sans-serif}</style>'
  return `${tailwind}<script type="text/component">${own}</script>`
}

/** A page around a diagram. It is drawn by libraries/parts/diagram.js. */
export const diagramPage = (words: string) => ({
  marks: '<script library="mermaid"></script><script library="diagram"></script>',
  html: `<script type="text/plain" id="diagram">${words.replace(/<\/script/gi, '<\\/script')}</script>`,
})
