// Office Open XML. Read only the document, sheets or slides, never embedded files or links.

import { panel } from '../text/panel'
import { numbers } from './excel'
import { problem, strictText } from './decode'
import { officeParts, WORDS, type OfficePart } from './zip'

const types = {
  docx: 'application/vnd.openxmlformats-officedocument.wordprocessingml.document',
  xlsx: 'application/vnd.openxmlformats-officedocument.spreadsheetml.sheet',
  pptx: 'application/vnd.openxmlformats-officedocument.presentationml.presentation',
}
const bad = () => problem('office_bad')
const child = (node: Element, name: string) => Array.from(node.children).find((c) => c.localName === name)

function xml(bytes: Uint8Array | undefined, root?: string, cut = false) {
  if (!bytes) throw bad()
  let source = strictText(bytes, cut)
  if (source.includes('<!DOCTYPE') || source.includes('<?xml-stylesheet')) throw bad()
  if (cut) source = completeRows(source)
  const doc = new DOMParser().parseFromString(source, 'application/xml')
  if ((root && doc.documentElement.localName !== root) || doc.getElementsByTagName('parsererror').length) throw bad()
  return doc.documentElement
}

/** Stop at a row boundary, even if the byte limit fell inside a character or cell.
 *  The XML parser still validates the entire retained prefix. */
function completeRows(source: string) {
  const worksheet = /<([\w.-]+:)?worksheet[\s>]/.exec(source)
  const data = /<([\w.-]+:)?sheetData[\s>]/.exec(source)
  let end = 0
  for (const match of source.matchAll(/<\/(?:[\w.-]+:)?row\s*>/g)) end = match.index! + match[0].length
  if (!worksheet || !data || !end) throw problem('office_full')
  return source.slice(0, end) + `</${data[1] ?? ''}sheetData></${worksheet[1] ?? ''}worksheet>`
}

const usual = { docx: 'word/document.xml', xlsx: 'xl/workbook.xml', pptx: 'ppt/presentation.xml' }

function relationships(bytes: Uint8Array | undefined) {
  const root = xml(bytes)
  if (root.localName !== 'Relationships') throw bad()
  return Array.from(root.children, (rel) => {
    const attrs = Array.from(rel.attributes)
    const id = attrs.find((a) => a.name === 'Id')?.value
    const type = attrs.find((a) => a.name === 'Type')?.value
    const target = attrs.find((a) => a.name === 'Target')?.value
    return { id, type, target: rel.getAttribute('TargetMode') === 'External' ? undefined : target }
  })
}

async function mainPart(part: OfficePart, type: keyof typeof types) {
  const links = await part('_rels/.rels')
  if (!links) return usual[type]
  const main = relationships(links).find((r) => r.type?.endsWith('/officeDocument'))
  const path = main?.target?.replace(/^\//, '')
  if (!path || !path.endsWith('.xml')
    || /[:\\?#]/.test(path) || path.split('/').some((p) => !p || p === '.' || p === '..')) throw bad()
  return path
}

/** Word and PowerPoint split even a single word into runs. Only paragraphs and cells separate them. */
function paragraphs(root: Element) {
  const out: string[] = []
  function visit(node: Element, depth: number) {
    if (depth > 128) throw bad()
    const tag = node.localName
    if (tag === 'pPr' || tag === 'del' || tag === 'moveFrom' || tag === 'Fallback') return
    if (tag === 't') return void out.push(node.textContent ?? '')
    if (tag === 'tab') return void out.push('\t')
    if (tag === 'br' || tag === 'cr') return void out.push('\n')
    for (const c of node.children) visit(c, depth + 1)
    if (tag === 'p') out.push('\n')
    if (tag === 'tc') {
      if (out.at(-1) === '\n') out.pop()
      out.push('\t')
    }
    if (tag === 'tr') {
      if (out.at(-1) === '\t') out.pop()
      out.push('\n')
    }
  }
  visit(root, 0)
  const text = out.join('').trimEnd()
  return text.replace(/^\n+/, '')
}

/** Rich strings can also contain phonetic readings, which would repeat the words. */
function stringOf(node: Element) {
  let words = ''
  for (const c of node.children) {
    if (c.localName === 't') words += c.textContent
    if (c.localName === 'r') words += child(c, 't')?.textContent ?? ''
  }
  return words
}

function value(cell: Element, strings: string[], number: ReturnType<typeof numbers>) {
  const type = cell.getAttribute('t')
  const inline = child(cell, 'is')
  if (inline) return stringOf(inline)
  const saved = child(cell, 'v')?.textContent
  if (type === 's') {
    const word = saved && /^\d+$/.test(saved) ? strings[Number(saved)] : undefined
    if (word === undefined) throw bad()
    return word
  }
  if (type === 'b' && saved) return saved === '1' ? 'TRUE' : 'FALSE'
  if (saved && (!type || type === 'n')) return number(cell.getAttribute('s'), saved)
  // A formula without a cached result can only be shown as written. Never run it.
  const formula = child(cell, 'f')?.textContent
  return saved || (formula ? '=' + formula : '')
}

function sheet(root: Element, strings: string[], number: ReturnType<typeof numbers>, room: number, cut: boolean) {
  const data = child(root, 'sheetData')
  if (!data) throw bad()
  const lines: string[] = []
  let lastRow = 0
  for (const row of data.children) {
    if (row.localName !== 'row') continue
    lastRow = Number(row.getAttribute('r')) || lastRow + 1
    let line = ''
    let last = 0
    for (const cell of row.children) {
      if (cell.localName !== 'c') continue
      // Excel doesn't write empty cells. Keep the values under their own headings.
      const ref = cell.getAttribute('r')
      let col = last + 1
      if (ref) {
        const letters = /^([A-Z]{1,3})[0-9]+$/.exec(ref)?.[1]
        if (!letters) throw bad()
        col = 0
        for (const letter of letters) col = col * 26 + letter.charCodeAt(0) - 64
        if (col <= last || col > 16384) throw bad()
      }
      const word = value(cell, strings, number)
      const gap = col - Math.max(1, last)
      // One shared string may occur thousands of times.
      room -= gap + word.length
      if (room < 0) throw problem('office_full')
      line += '\t'.repeat(gap) + word
      last = col
    }
    if (line.trim()) lines.push(line.trimEnd())
  }
  if (cut) {
    if (!lines.length) throw problem('office_full')
    lines.unshift(panel.shortSheet(lastRow))
  }
  return lines.join('\n')
}

/** Follow the order in the workbook or presentation, which needn't be the order of the names in the zip. */
async function pages(part: OfficePart, path: string, excel: boolean) {
  const folder = path.slice(0, path.lastIndexOf('/') + 1)
  const name = path.slice(folder.length)
  const root = xml(await part(path), excel ? 'workbook' : 'presentation')
  const list = child(root, excel ? 'sheets' : 'sldIdLst')
  if (!list) throw bad()
  const rels = relationships(await part(`${folder}_rels/${name}.rels`))
  const charts = new Set<string>()
  const targets = new Map<string, string>()
  for (const { id, type, target } of rels) {
    if (!id || !target) continue
    if (targets.has(id)) throw bad()
    if (excel && (type?.endsWith('/chartsheet') || /(^|\/)chartsheets\//.test(target))) charts.add(id)
    targets.set(id, target.startsWith('/') ? target.slice(1) : folder + target)
  }
  const styles = excel && await part(folder + 'styles.xml')
  const date1904 = child(root, 'workbookPr')?.getAttribute('date1904')
  const number = numbers(styles ? xml(styles, 'styleSheet') : undefined, date1904 === '1' || date1904 === 'true')
  const shared = excel && await part(folder + 'sharedStrings.xml')
  const strings = shared ? Array.from(xml(shared, 'sst').children).filter((c) => c.localName === 'si').map(stringOf) : []
  const allowed = excel ? /^worksheets\/[^/]+\.xml$/ : /^slides\/[^/]+\.xml$/
  const seen = new Set<string>()
  const parts: string[] = []
  let room = WORDS
  let n = 0
  for (const item of list.children) {
    if (item.localName !== (excel ? 'sheet' : 'sldId')) continue
    const id = Array.from(item.attributes).find((a) => a.localName === 'id' && a.namespaceURI)?.value
    if (id && charts.has(id)) continue
    const path = id && targets.get(id)
    if (!path || !path.startsWith(folder) || !allowed.test(path.slice(folder.length)) || seen.has(path)) throw bad()
    seen.add(path)
    let cut = false
    const bytes = await part(path, excel ? () => { cut = true } : undefined)
    const page = xml(bytes, excel ? 'worksheet' : 'sld', cut)
    n++
    const content = excel ? sheet(page, strings, number, room, cut) : paragraphs(page)
    if (!content) continue
    const heading = excel ? `[Sheet: ${item.getAttribute('name') || n}]` : `[Slide ${n}]`
    room -= heading.length + content.length + 3
    if (room < 0) throw problem('office_full')
    parts.push(heading + '\n' + content)
    if (cut) break
  }
  return parts.join('\n\n')
}

export async function readOffice(file: Blob, type: keyof typeof types) {
  // Password-protected Office packages are wrapped in a compound binary file instead of a zip.
  const start = new Uint8Array(await file.slice(0, 8).arrayBuffer())
  if ([0xd0, 0xcf, 0x11, 0xe0, 0xa1, 0xb1, 0x1a, 0xe1].every((b, i) => start[i] === b)) throw problem('office_locked')
  try {
    const text = await officeParts(file, async (part) => {
      const path = await mainPart(part, type)
      if (type !== 'docx') return pages(part, path, type === 'xlsx')
      const body = child(xml(await part(path), 'document'), 'body')
      if (!body) throw bad()
      return paragraphs(body)
    })
    if (!text) throw problem('office_empty')
    return { mime: types[type], text }
  } catch (e) {
    if (e && typeof e === 'object' && 'code' in e && String(e.code).startsWith('office_')) throw e
    throw bad()
  }
}
