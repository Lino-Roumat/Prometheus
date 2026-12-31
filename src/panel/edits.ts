// A change to something a model wrote before: only the lines that become different, instead of all of it again.
// How to write one is told to models in core/src/chat/prompt.rs.

export interface Swap {
  find: string
  put: string
}

const FROM = /^\s*<{4,}\s*(?:SEARCH|FIND|ORIGINAL|OLD)\b/i
const TO = /^\s*={4,}\s*$/
const END = /^\s*>{4,}\s*(?:REPLACE|UPDATED|NEW|CHANGED)?\s*$/i
/** An end that nothing but a change has. */
const SURE = /^\s*>{4,}\s*(?:REPLACE|UPDATED|NEW|CHANGED)\s*$/i
/** What may still become the first mark, while it is being written. */
const BEGINS = /^\s*(?:<{0,3}|<{4,}\s*[a-z]{0,7})$/i

/** "The rest stays the same": a fragment, not something to open or keep. */
export const FRAGMENT = /^\s*(?:\/\/|#|--|;|<!--|\/\*|\{\/\*)?\s*(?:\.\.\.|…)\s*(?:$|.*(?:rest|existing|same|remaining|previous|unchanged|other)|(?:-->|\*\/))/im

/** A linked file reaches the model between two such marks, see `file_block` in core/src/chat/parts.rs, and a small
 *  model copies the last one along with the end of the file. */
const bare = (lines: string[]) => {
  const words = lines.join('\n')
  return /<file[\s>]/i.test(words) ? words : words.replace(/\n[ \t]*<\/file>\s*$/i, '')
}

/** Qwen4 left out the first mark of ten changes out of twelve. The other two still say what is meant, and a change that
 *  has no clear place is written again. */
function noFirstMark(lines: string[]): boolean {
  const middle = lines.findIndex((l) => TO.test(l))
  return middle > 0 && !lines.some((l) => /^\s*<{4,}/.test(l)) && lines.slice(middle).some((l) => SURE.test(l))
}

/** Null for something that is written whole. Empty while that can't be known yet. */
export function swapsOf(content: string, closed: boolean): Swap[] | null {
  if (!closed && BEGINS.test(content)) return []
  const lines = content.split('\n')
  if (!lines.some((l) => FROM.test(l)) && !noFirstMark(lines)) return null
  const out: { find: string[]; put: string[] | null }[] = []
  let into: string[] | null = null
  /** Lines outside of a change. They are the beginning of the next one when its first mark is missing. */
  let loose: string[] = []
  for (const line of lines) {
    const last = out.at(-1)
    if (FROM.test(line)) {
      out.push({ find: [], put: null })
      into = out.at(-1)!.find
      loose = []
    } else if (TO.test(line) && !into && loose.some((l) => l.trim())) {
      out.push({ find: loose, put: (into = []) })
      loose = []
    } else if (TO.test(line) && into && into === last!.find) into = last!.put = []
    // two changes without a mark between them: nobody knows what goes where
    else if (TO.test(line) && into && into === last!.put) last!.find = []
    else if (END.test(line)) [into, loose] = [null, []]
    else (into ?? loose).push(line)
  }
  // without the second mark nobody knows what goes there, and it must not turn into nothing
  return out.map(({ find, put }) => ({ find: put ? bare(find) : '', put: put ? bare(put) : '' }))
}

interface Line {
  n: number
  text: string
}
const filled = (text: string): Line[] => text.split('\n').map((l, n) => ({ n, text: l.trim() })).filter((l) => l.text)
const indent = (line: string) => /^[ \t]*/.exec(line)![0]

/** Where these lines are, without looking at blank lines and at how far they are indented. */
function places(all: Line[], some: Line[]): [number, number][] {
  const out: [number, number][] = []
  for (let i = 0; some.length && i + some.length <= all.length; i++)
    if (some.every((l, k) => l.text === all[i + k]!.text)) out.push([all[i]!.n, all[i + some.length - 1]!.n])
  return out
}

/** Moves lines as far to the right or left as the place they go to. */
function moved(put: string, from: string, to: string): string {
  if (from === to) return put
  return put.split('\n').map((l) => (!l.trim() ? l : l.startsWith(from) ? to + l.slice(from.length) : l)).join('\n')
}

/** Cut here, a word or a number would come apart: "cost = 10" is not in "cost = 100" or "cost = 10.5", and "width: 9" is
 *  not in "max-width: 9". */
const inTwo = (left: string, right: string) =>
  (/[\p{L}\p{N}_$]$/u.test(left) && /^[\p{L}\p{N}_$]/u.test(right)) || (/[\p{L}\p{N}_]-$/u.test(left) && /^\p{L}/u.test(right)) || (/\d\.$/.test(left) && /^\d/.test(right)) || (/\d$/.test(left) && /^\.\d/.test(right))

/** Every place of these words in a line, or in several. */
function inside(content: string, words: string): number[] {
  const out: number[] = []
  for (let at = content.indexOf(words); at >= 0; at = content.indexOf(words, at + 1)) {
    const end = at + words.length
    if (!inTwo(content.slice(Math.max(0, at - 3), at), words) && !inTwo(words, content.slice(end, end + 3))) out.push(at)
  }
  return out
}

/** Files from Windows end their lines in another way than models do. Theirs stays. */
function swap(content: string, { find, put }: Swap): string | null {
  if (!content.includes('\r\n') || /(?:^|[^\r])\n/.test(content)) return putIn(content, find, put)
  const plain = (words: string) => words.replace(/\r\n/g, '\n')
  return putIn(plain(content), plain(find), plain(put))?.replace(/\n/g, '\r\n') ?? null
}

function putIn(content: string, find: string, put: string): string | null {
  if (!find.trim() || (FRAGMENT.test(put) && !FRAGMENT.test(find))) return null
  const all = filled(content)
  const some = filled(find)
  let there = places(all, some)
  if (there.length > 1) {
    // the same lines in several places: how they are indented may tell which ones are meant
    const lines = content.split('\n')
    const first = find.split('\n').find((l) => l.trim())!
    there = there.filter(([from]) => lines[from]!.trimEnd() === first.trimEnd())
  }
  if (there.length === 1) {
    const [from, to] = there[0]!
    const lines = content.split('\n')
    const words = moved(put, indent(find.split('\n').find((l) => l.trim())!), indent(lines[from]!))
    return [...lines.slice(0, from), ...(put.trim() ? [words.replace(/^(?:[ \t]*\n)+|(?:\n[ \t]*)+$/g, '')] : []), ...lines.slice(to + 1)].join('\n')
  }
  if (there.length) return null
  // a part of a line
  const [at, more] = inside(content, find.trim())
  if (at !== undefined && more === undefined) return content.slice(0, at) + put.trim() + content.slice(at + find.trim().length)
  // models sometimes repeat a change they made before
  return places(all, filled(put)).length === 1 ? content : null
}

/** The lines of the first change that has no clear place. */
export function misfit(content: string, swaps: Swap[]): string {
  for (const s of swaps) {
    const next = swap(content, s)
    if (next === null) return s.find
    content = next
  }
  return ''
}

/** A change that is still being written, and the lines that are different by now. */
export interface Written {
  content: string
  from: number
  to: number
}
/** What is there of the changes so far. Null before the first of them has its place. */
export function written(content: string, swaps: Swap[]): Written | null {
  let last: Written | null = null
  for (const s of swaps) {
    const before: string = last?.content ?? content
    const now = swap(before, s)
    if (now === null || now === before) continue
    const [a, b] = [before.split('\n'), now.split('\n')]
    const most = Math.min(a.length, b.length)
    let from = 0
    while (from < most && a[from] === b[from]) from++
    let same = 0
    while (same < most - from && a.at(-1 - same) === b.at(-1 - same)) same++
    last = { content: now, from, to: b.length - same }
  }
  return last
}

/** All of it with the changes in it, or null when one of them has no clear place. A half of them could break it. */
export function changed(content: string, swaps: Swap[]): string | null {
  let now: string | null = content
  for (const s of swaps) if ((now = swap(now, s)) === null) return null
  return swaps.length ? now : null
}
