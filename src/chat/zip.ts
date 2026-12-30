// Opening a zip: the words of every file in it that holds words, and the names of the others.
// A zip can come from anywhere, so its limits count what really comes out, not what it says about itself.

import { BlobReader, configure, ZipReader, type FileEntry } from '@zip.js/zip.js'
import { holdsWords, isPdf, problem } from './decode'

export interface Opened {
  files: { name: string; text: string }[]
  /** Files that could not be read. A name with "/" at its end is a whole folder. */
  left: string[]
}

const MB = 1024 * 1024
/** All words together. More than any model can take in, so the person should choose what matters. */
export const WORDS = 5 * MB
/** One file of words, and one PDF. Longer ones are left out. */
const ONE = 2 * MB
const PDF = 20 * MB
const MANY = 10_000

/** What computers add by themselves. Nobody misses it. */
const LITTER = /(^|\/)(__MACOSX\/|\.DS_Store$|Thumbs\.db$|desktop\.ini$)/i
/** Folders that tools fill by themselves, with thousands of files nobody wrote. */
const FILLED = /^(.*?\/)?(node_modules|\.git|\.gradle|\.venv|__pycache__)\//

/** Null for a file that holds no words or is too long. It stops as soon as that is known. */
async function unpack(entry: FileEntry, remaining?: number, onCut?: () => void): Promise<Uint8Array<ArrayBuffer> | null> {
  const parts: Uint8Array<ArrayBuffer>[] = []
  const pdf = remaining === undefined && isPdf(entry.filename)
  const limit = pdf ? PDF : Math.min(ONE, remaining ?? ONE)
  let size = 0
  let cut = false
  const sink = new WritableStream<Uint8Array<ArrayBuffer>>({
    write(part) {
      const room = limit - size
      size += part.length
      if (!parts.length && !pdf && !holdsWords(part)) throw problem('not_text')
      if (size > limit) {
        if (onCut) {
          parts.push(part.slice(0, room))
          cut = true
        }
        throw problem('not_text')
      }
      parts.push(part)
    },
  })
  try {
    await entry.getData(sink, { checkSignature: true })
  } catch {
    if (!cut) {
      if (remaining !== undefined && size > limit) throw problem('office_full')
      return null
    }
    // Only a worksheet may keep a prefix. It must mark the missing rows.
    onCut?.()
  }
  return new Uint8Array(await new Blob(parts).arrayBuffer())
}

/** `read` takes the words out of one file. With `large`, what is too much for that is only named: all of the zip can
 *  still be put into a folder. */
export async function openZip(zip: Blob, read: (name: string, bytes: Uint8Array<ArrayBuffer>) => Promise<string>, large = false): Promise<Opened> {
  // the browser unpacks beside us anyway, so another worker is not worth its start
  configure({ useWebWorkers: false })
  const reader = new ZipReader(new BlobReader(zip))
  try {
    const all = await reader.getEntries().catch(() => { throw problem('bad_file') })
    const entries = all.filter((e): e is FileEntry => !e.directory && !LITTER.test(e.filename))
    const files: Opened['files'] = []
    const left = new Set<string>()
    let letters = 0
    for (const e of entries) {
      // some programs write folders the way Windows does
      const name = e.filename.replaceAll('\\', '/')
      const filled = FILLED.exec(name)?.[0]
      if (filled) {
        left.add(filled)
        continue
      }
      if (e.encrypted) throw problem('zip_locked')
      if (files.length + left.size >= MANY) {
        if (large) break
        throw problem('zip_too_full')
      }
      const bytes = letters > WORDS ? null : await unpack(e)
      const text = bytes && (await read(name, bytes).catch(() => null))
      if (text === null) {
        left.add(name)
        continue
      }
      letters += text.length
      if (letters > WORDS && !large) throw problem('zip_too_full')
      files.push({ name, text })
    }
    return { files, left: [...left] }
  } finally {
    void reader.close()
  }
}

export type OfficePart = (name: string, onCut?: () => void) => Promise<Uint8Array | undefined>

/** Only inflate the XML parts the document names. Count actual bytes even for repeated references. */
export async function officeParts(file: Blob, read: (part: OfficePart) => Promise<string>) {
  configure({ useWebWorkers: false })
  const reader = new ZipReader(new BlobReader(file))
  const entries = new Map<string, FileEntry>()
  let remaining = WORDS
  try {
    let count = 0
    for await (const entry of reader.getEntriesGenerator()) {
      if (++count > MANY) throw problem('office_full')
      if (entry.encrypted) throw problem('office_locked')
      if (entry.directory) continue
      const name = entry.filename.replaceAll('\\', '/')
      if (entries.has(name)) throw problem('office_bad')
      entries.set(name, entry)
    }
    return await read(async (name, onCut) => {
      const entry = entries.get(name)
      if (!entry) return
      const bytes = await unpack(entry, remaining, onCut)
      if (!bytes) throw problem('office_bad')
      remaining -= bytes.length
      return bytes
    })
  } finally {
    void reader.close()
  }
}
