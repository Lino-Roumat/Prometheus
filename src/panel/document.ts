// Offline text exports. Never resolve a document link, embed remote content or execute HTML.
export function lines(source: string) {
  if (!source.trim() || source.length > 500_000) throw RangeError()
  let code = false
  return source.replace(/\r\n?/g, '\n').split('\n').flatMap(raw => {
    if (/^\s*\x60\x60\x60/.test(raw)) { code = !code; return [] }
    const heading = code ? undefined : /^(#{1,6})\s+/.exec(raw)
    const value = code ? raw : raw.slice(heading?.[0].length ?? 0)
      .replace(/^\s*[-*+] /, '• ').replace(/\*\*([^*]+)\*\*/g, '$1')
    return [{ value: value.replace(/\t/g, '    '), size: heading ? (heading[1]!.length === 1 ? 22 : 16) : 11 }]
  })
}

export function parts(source: string) {
  const xml = (s: string) => s.replace(/[^\u0009\u000a\u000d\u0020-\ud7ff\ue000-\ufffd\u{10000}-\u{10ffff}]/gu, '')
    .replaceAll('&', '&amp;').replaceAll('<', '&lt;').replaceAll('>', '&gt;')
  const body = lines(source).map(({ value, size }) =>
    '<w:p><w:r><w:rPr>' + (size > 11 ? '<w:b/>' : '') + '<w:sz w:val="' + size * 2 +
    '"/></w:rPr><w:t xml:space="preserve">' + xml(value) + '</w:t></w:r></w:p>').join('')
  return {
    '[Content_Types].xml': '<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Override PartName="/word/document.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"/></Types>',
    '_rels/.rels': '<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="word/document.xml"/></Relationships>',
    'word/document.xml': '<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><w:body>' + body + '<w:sectPr><w:pgSz w:w="11906" w:h="16838"/></w:sectPr></w:body></w:document>',
  }
}

export async function word(source: string) {
  const { ZipWriter, BlobWriter, TextReader } = await import('@zip.js/zip.js')
  const output = new ZipWriter(new BlobWriter(), { useWebWorkers: false, level: 0 })
  for (const [name, content] of Object.entries(parts(source))) await output.add(name, new TextReader(content))
  return output.close()
}

// A single reusable A4 canvas keeps the PC's font coverage, including non-Latin scripts.
export async function pdf(source: string) {
  const rows = lines(source)
  const canvas = document.createElement('canvas')
  canvas.width = 1190
  canvas.height = 1684
  const ctx = canvas.getContext('2d')!
  ctx.scale(2, 2)
  let y = 0
  function clear() {
    ctx.fillStyle = '#fff'
    ctx.fillRect(0, 0, 595, 842)
    ctx.fillStyle = '#151515'
    y = 48
  }
  clear()
  const images: Blob[] = []
  async function finish() {
    if (images.length >= 60) throw RangeError()
    images.push(await new Promise<Blob>((ok, fail) => canvas.toBlob(b => b ? ok(b) : fail(Error()), 'image/jpeg', 0.94)))
    clear()
  }
  for (const { value, size } of rows) {
    ctx.font = (size > 11 ? 'bold ' : '') + size + 'px sans-serif'
    const draw = async (line: string) => {
      if (y + size + 6 > 794) await finish()
      ctx.fillText(line, 48, y + size, 499)
      y += size + 6
    }
    let line = ''
    for (const word of value.match(/\S+|\s+/gu) ?? []) {
      if (line && ctx.measureText(line + word).width > 499) {
        await draw(line)
        line = ''
        if (!word.trim()) continue
      }
      if (ctx.measureText(word).width <= 499) line += word
      else for (const ch of word) {
        if (ctx.measureText(line + ch).width > 499) { await draw(line); line = '' }
        line += ch
      }
    }
    await draw(line)
  }
  await finish()
  return assemble(images)
}

export function assemble(images: Blob[]) {
  const out: BlobPart[] = []
  let length = 0
  function write(part: string | Blob) {
    out.push(part)
    length += typeof part === 'string' ? part.length : part.size // all syntax is ASCII
  }
  const offsets = [0]
  function object(...parts: (string | Blob)[]) {
    writeStart()
    for (const part of parts) write(part)
    write('\nendobj\n')
  }
  function writeStart() {
    offsets.push(length)
    write((offsets.length - 1) + ' 0 obj\n')
  }
  write('%PDF-1.4\n')
  object('<< /Type /Catalog /Pages 2 0 R >>')
  object('<< /Type /Pages /Count ' + images.length + ' /Kids [' + images.map((_, i) => (3 + 3*i) + ' 0 R').join(' ') + '] >>')
  for (const image of images) {
    const n = offsets.length
    object('<< /Type /Page /Parent 2 0 R /MediaBox [0 0 595 842] /Resources << /XObject << /Im ' + (n+1) + ' 0 R >> >> /Contents ' + (n+2) + ' 0 R >>')
    object('<< /Type /XObject /Subtype /Image /Width 1190 /Height 1684 /ColorSpace /DeviceRGB /BitsPerComponent 8 /Filter /DCTDecode /Length ' + image.size + ' >>\nstream\n', image, '\nendstream')
    const draw = 'q 595 0 0 842 0 0 cm /Im Do Q\n'
    object('<< /Length ' + draw.length + ' >>\nstream\n' + draw + 'endstream')
  }
  const start = length
  write('xref\n0 ' + offsets.length + '\n0000000000 65535 f \n')
  for (const offset of offsets.slice(1)) write(String(offset).padStart(10, '0') + ' 00000 n \n')
  write('trailer\n<< /Size ' + offsets.length + ' /Root 1 0 R >>\nstartxref\n' + start + '\n%%EOF\n')
  return new Blob(out, { type: 'application/pdf' })
}
