import { TextReader, Uint8ArrayWriter, ZipWriter } from '@zip.js/zip.js'
import { expect, say, test } from './phones'
import { answer, ask, box } from './run'

async function pack(name: string, parts: Record<string, string>, password?: string) {
  const zip = new ZipWriter(new Uint8ArrayWriter(), { password, useWebWorkers: false })
  for (const [path, body] of Object.entries(parts)) await zip.add(path, new TextReader(body))
  return { name, mimeType: 'application/zip', buffer: Buffer.from(await zip.close()) }
}

const word = (body: string) => `<w:document xmlns:w="urn:word"><w:body>${body}</w:body></w:document>`
const paragraph = (words: string) => `<w:p><w:r><w:t>${words}</w:t></w:r></w:p>`
const book = {
  'xl/workbook.xml': '<workbook xmlns:r="urn:rels"><sheets><sheet name="Crew" r:id="crew"/><sheet name="Trip" r:id="trip"/></sheets></workbook>',
  'xl/_rels/workbook.xml.rels': '<Relationships><Relationship Id="trip" Target="/xl/worksheets/sheet1.xml"/><Relationship Id="crew" Target="worksheets/sheet2.xml"/></Relationships>',
  'xl/sharedStrings.xml': '<sst><si><r><t>Ma</t></r><r><t>ren</t></r><rPh><t>ignored</t></rPh></si></sst>',
  'xl/worksheets/sheet1.xml': '<worksheet><sheetData><row><c t="inlineStr"><is><t>Harbour</t></is></c><c t="b"><v>1</v></c></row></sheetData></worksheet>',
  'xl/worksheets/sheet2.xml': '<worksheet><sheetData><row><c r="A2" t="s"><v>0</v></c><c r="C2"><f>6*7</f><v>42</v></c></row></sheetData></worksheet>',
}

async function documents() {
  const plan = await pack('plan.DOCX', {
    'word/document.xml': word('<w:p><w:r><w:t>Sun</w:t></w:r><w:r><w:t>set &amp; tide</w:t></w:r></w:p>' +
      `<w:tbl><w:tr><w:tc>${paragraph('Pier')}</w:tc><w:tc>${paragraph('South')}</w:tc></w:tr></w:tbl>`),
    'word/comments.xml': 'private comment',
    'word/media/photo.png': 'picture',
  })
  const crew = await pack('crew.xlsx', book)
  const talk = await pack('talk.pptx', {
    'ppt/presentation.xml': '<p:presentation xmlns:p="urn:p" xmlns:r="urn:r"><p:sldIdLst><p:sldId id="256" r:id="b"/><p:sldId id="257" r:id="a"/></p:sldIdLst></p:presentation>',
    'ppt/_rels/presentation.xml.rels': '<Relationships><Relationship Id="a" Target="slides/slide1.xml"/><Relationship Id="b" Target="slides/slide2.xml"/></Relationships>',
    'ppt/slides/slide1.xml': '<sld><tbl><tr><tc><p><t>Route</t></p></tc><tc><p><t>North</t></p></tc></tr></tbl></sld>',
    'ppt/slides/slide2.xml': '<sld xmlns:a="urn:a"><a:p><a:r><a:t>Sail</a:t></a:r><a:r><a:t>boat</a:t></a:r></a:p></sld>',
    'ppt/notesSlides/notesSlide1.xml': 'private notes',
  })
  return [plan, { ...crew, mimeType: '' }, { ...talk, mimeType: 'application/vnd.openxmlformats-officedocument.presentationml.presentation' }]
}

test('Office attachments send only the words and tables in reading order', async ({ page, open }) => {
  await open('ollama')
  const files: Record<string, string> = {}
  page.on('request', (r) => {
    if (r.url().endsWith('/api/call/add_file')) {
      const file = r.postDataJSON()
      files[file.name] = file.text
    }
  })
  await page.locator('.composer input[type=file]').setInputFiles(await documents())
  await expect(page.locator('.composer .chip')).toHaveCount(3)
  expect(files).toEqual({
    'plan.DOCX': 'Sunset & tide\nPier\tSouth',
    'crew.xlsx': '[Sheet: Crew]\nMaren\t\t42\n\n[Sheet: Trip]\nHarbour\tTRUE',
    'talk.pptx': '[Slide 1]\nSailboat\n\n[Slide 2]\nRoute\tNorth',
  })
  await ask(page, 'What is in the files?')
  await expect(answer(page)).toContainText('Sailboat')
  await page.getByRole('button', { name: 'Open side panel' }).click()
  const panel = page.getByRole('complementary', { name: 'Side panel' })
  await panel.getByRole('button', { name: 'crew.xlsx' }).click()
  await expect(panel.locator('.panel-words')).toContainText('Maren')
  await expect(panel).toContainText('Pictures and formatting are left out')
})

test('all three Office formats can be added from the phone and read in the chat', async ({ add }) => {
  const { phone } = await add('ollama')
  await phone.getByRole('button', { name: 'Add to your message' }).tap()
  const picked = phone.waitForEvent('filechooser')
  await phone.getByRole('dialog').getByRole('button', { name: 'Choose a file' }).tap()
  await (await picked).setFiles(await documents())
  await expect(phone.locator('.composer .chip')).toHaveCount(3)
  await say(phone, 'Read all my files')
  for (const words of ['Sunset', 'Maren', 'Sailboat']) await expect(answer(phone)).toContainText(words)
})

test('the answer says when only parts of a long document fit', async ({ page, open }) => {
  await open('ollama')
  const body = paragraph('A line about the sea and its tides.\n'.repeat(9000)) + paragraph('The keeper is Maren.')
  await page.locator('.composer input[type=file]').setInputFiles(await pack('sea.docx', { 'word/document.xml': word(body) }))
  await expect(page.locator('.composer .chip')).toContainText('sea.docx')
  await ask(page, 'Who is the keeper?')
  await expect(answer(page).getByText(/^What you added is longer than the model’s memory/)).toBeVisible()
  await expect(answer(page)).toContainText('The keeper is Maren.')
})

test('locked, damaged, empty and unsupported files leave the draft alone', async ({ page, open }) => {
  await open('ollama')
  await box(page).fill('keep this')
  const input = page.locator('.composer input[type=file]')
  const why = page.getByRole('alert')
  await input.setInputFiles(await pack('bad.docx', { 'word/document.xml': word('<w:p>') }))
  await expect(why).toContainText('damaged or incomplete')
  await input.setInputFiles(await pack('locked.xlsx', book, 'tide'))
  await expect(why).toContainText('without a password')
  await input.setInputFiles(await pack('empty.docx', { 'word/document.xml': word('<w:drawing/>') }))
  await expect(why).toContainText('No readable text')
  await input.setInputFiles({ name: 'secret.pptx', mimeType: '', buffer: Buffer.from('d0cf11e0a1b11ae1', 'hex') })
  await expect(why).toContainText('without a password')
  await input.setInputFiles(await pack('macro.xlsm', book))
  await expect(why).toContainText('without macros')
  await input.setInputFiles(await pack('missing.xlsx', { 'xl/workbook.xml': book['xl/workbook.xml'] }))
  await expect(why).toContainText('damaged or incomplete')
  await input.setInputFiles({ name: 'old.doc', mimeType: '', buffer: Buffer.from('old') })
  await expect(why).toContainText('Save a copy as .docx')
  await expect(box(page)).toHaveValue('keep this')
  await expect(page.locator('.composer .chip')).toHaveCount(0)
})

test('limits count both inflated XML and repeated spreadsheet strings', async ({ page, open }) => {
  await open('ollama')
  const input = page.locator('.composer input[type=file]')
  await input.setInputFiles(await pack('huge.docx', { 'word/document.xml': word(paragraph('x'.repeat(2 * 1024 * 1024))) }))
  await expect(page.getByRole('alert')).toContainText('too large when unpacked')
  await input.setInputFiles(await pack('blocked.docx', { 'word/document.xml': '<!DOCTYPE document>' + word(paragraph('test')) }))
  await expect(page.getByRole('alert')).toContainText('damaged or incomplete')
  await input.setInputFiles(await pack('huge.xlsx', {
    ...book,
    'xl/sharedStrings.xml': `<sst><si><t>${'x'.repeat(30000)}</t></si></sst>`,
    'xl/worksheets/sheet2.xml': `<worksheet><sheetData>${'<row><c t="s"><v>0</v></c></row>'.repeat(200)}</sheetData></worksheet>`,
  }))
  await expect(page.getByRole('alert')).toContainText('too large when unpacked')
  await expect(page.locator('.composer .chip')).toHaveCount(0)
})

test('Excel uses the cell formats and both calendars, skipping only chart sheets', async ({ page, open }) => {
  await open('ollama')
  const files: Record<string, string> = {}
  page.on('request', (r) => {
    if (r.url().endsWith('/api/call/add_file')) {
      const file = r.postDataJSON()
      files[file.name] = file.text
    }
  })
  const dated = (mac: boolean) => pack(mac ? 'mac.xlsx' : 'pc.xlsx', {
    ...book,
    'xl/workbook.xml': book['xl/workbook.xml'].replace('<sheets>', `<workbookPr date1904="${mac ? 1 : 0}"/><sheets><sheet name="Chart" r:id="chart"/>`),
    'xl/_rels/workbook.xml.rels': book['xl/_rels/workbook.xml.rels'].replace('<Relationships>', '<Relationships><Relationship Id="chart" Type="urn:rels/chartsheet" Target="chartsheets/sheet1.xml"/>'),
    'xl/chartsheets/sheet1.xml': '<chartsheet/>',
    'xl/styles.xml': '<styleSheet><numFmts><numFmt numFmtId="164" formatCode="[$-409]dd mmmm yyyy hh:mm"/></numFmts>' +
      '<cellXfs><xf numFmtId="0"/><xf numFmtId="14"/><xf numFmtId="20"/><xf numFmtId="9"/><xf numFmtId="164"/></cellXfs></styleSheet>',
    'xl/worksheets/sheet2.xml': `<worksheet><sheetData><row><c><v>46217</v></c><c s="1"><v>${mac ? 44755 : 46217}</v></c>` +
      `<c s="2"><v>0.5</v></c><c s="3"><f>1/4</f><v>0.25</v></c><c s="4"><v>${mac ? 44755.75 : 46217.75}</v></c></row></sheetData></worksheet>`,
  })
  await page.locator('.composer input[type=file]').setInputFiles([await dated(false), await dated(true)])
  await expect(page.locator('.composer .chip')).toHaveCount(2)
  const result = '[Sheet: Crew]\n46217\t2026-07-14\t12:00\t25%\t2026-07-14 18:00\n\n[Sheet: Trip]\nHarbour\tTRUE'
  expect(files).toEqual({ 'pc.xlsx': result, 'mac.xlsx': result })
})

test('a long worksheet keeps complete rows and names the cutoff', async ({ page, open }) => {
  await open('ollama')
  const rows = Array.from({ length: 6000 }, (_, i) =>
    `<row r="${i + 1}">${`<c t="inlineStr"><is><t>Row ${i + 1}</t></is></c>`.repeat(10)}</row>`).join('')
  const sheet = await pack('big.xlsx', { ...book, 'xl/worksheets/sheet2.xml': `<worksheet><sheetData>${rows}</sheetData></worksheet>` })
  const sent = page.waitForRequest((r) => r.url().endsWith('/api/call/add_file'))
  await page.locator('.composer input[type=file]').setInputFiles(sheet)
  await expect(page.locator('.composer .chip')).toContainText('big.xlsx')
  const lines = (await sent).postDataJSON().text.split('\n') as string[]
  const last = lines.length - 2
  expect(last).toBeGreaterThan(1)
  expect(last).toBeLessThan(6000)
  expect(lines[1]).toContain(`Rows after row ${last} and any later sheets were left out`)
  expect(lines[2]).toBe(Array(10).fill('Row 1').join('\t'))
  expect(lines.at(-1)).toBe(Array(10).fill(`Row ${last}`).join('\t'))
})

test('Word follows the package relationship and keeps real tabs only', async ({ page, open }) => {
  await open('ollama')
  const file = await pack('tabs.docx', {
    '_rels/.rels': '<Relationships><Relationship Id="doc" Type="urn:rels/officeDocument" Target="/word/document2.xml"/></Relationships>',
    'word/document.xml': word(paragraph('Wrong part')),
    'word/document2.xml': word('<w:p><w:pPr><w:tabs><w:tab w:pos="600"/></w:tabs></w:pPr><w:r><w:t>Port</w:t><w:tab/><w:t>East</w:t></w:r></w:p>'),
  })
  const sent = page.waitForRequest((r) => r.url().endsWith('/api/call/add_file'))
  await page.locator('.composer input[type=file]').setInputFiles(file)
  expect((await sent).postDataJSON().text).toBe('Port\tEast')
  await ask(page, 'Read this file')
  await expect(answer(page)).toContainText('East')
  await page.getByRole('button', { name: 'Open side panel' }).click()
  const panel = page.getByRole('complementary', { name: 'Side panel' })
  await panel.getByRole('button', { name: 'tabs.docx' }).click()
  await expect(panel).toContainText('headers, footers, footnotes and speaker notes')
})
