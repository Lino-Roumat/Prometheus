import { expect, test } from 'vitest'
import { BlobReader, TextWriter, ZipReader } from '@zip.js/zip.js'
import { assemble, parts, word } from './document'

test('Word preserves paragraphs and Unicode without active markup', async () => {
  const blob = await word('# Café & tea\n<test>\nLast')
  const zip = new ZipReader(new BlobReader(blob))
  try {
    const entries = await zip.getEntries()
    expect(entries.map(e => e.filename)).toEqual(Object.keys(parts('test')))
    const doc = entries.find(e => e.filename === 'word/document.xml')
    if (!doc || doc.directory) throw Error()
    const content = await doc.getData(new TextWriter(), { useWebWorkers: false })
    expect(content).toContain('Café &amp; tea')
    expect(content).toContain('&lt;test&gt;')
    expect(content.match(/<w:p>/g)).toHaveLength(3)
  } finally { await zip.close() }
  await expect(word('   ')).rejects.toThrow()
})

test('PDF offsets count image bytes including binary data', async () => {
  const image = new Blob([new Uint8Array([0xff, 0xd8, 0xff, 0xd9])])
  const file = await assemble([image, image]).text()
  expect(file).toContain('/Count 2')
  expect(file.indexOf('xref')).toBe(Number(file.split('startxref\n')[1]!.split('\n')[0]))
  const entries = file.split('xref\n')[1]!.split('\n').slice(2, 10)
  entries.forEach((line, i) => expect(file.slice(Number(line.slice(0, 10)))).toMatch(new RegExp('^' + (i + 1) + ' 0 obj')))
})
