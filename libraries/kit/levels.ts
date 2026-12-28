// A level is drawn with letters, one for each square, so that people and models can read and change it.

export interface Level {
  /** The letters, row by row. */
  cells: string[][]
  wide: number
  high: number
}

const EMPTY = new Set(['.', ' ', '_', '\u00a0'])
export const isEmpty = (letter: string | undefined) => letter === undefined || EMPTY.has(letter)

/** One drawing, as a text of many lines or as a list of them. */
export function levelOf(drawn: string | string[]): Level {
  const lines = (typeof drawn === 'string' ? drawn.split('\n') : drawn).map((l) => l.trimEnd())
  while (lines.length && !lines[0]!.trim()) lines.shift()
  while (lines.length && !lines.at(-1)!.trim()) lines.pop()
  // as far as the code around it is moved in
  const moved = Math.min(...lines.filter((l) => l.trim()).map((l) => l.length - l.trimStart().length))
  const cells = lines.map((l) => [...l.slice(moved)])
  const wide = Math.max(0, ...cells.map((r) => r.length))
  return { cells: cells.map((r) => [...r, ...Array<string>(wide - r.length).fill('.')]), wide, high: cells.length }
}

/** All levels of a game. "ready" stands for those that come with the kit. Lines that were written as texts of their own
 *  are one drawing, because no level has only one. An empty drawing is none. */
export function levelsOf(told: (string | string[])[] | undefined, ready: string[]): Level[] {
  const drawings: (string | string[])[] = []
  let lines: string[] | undefined
  for (const one of told?.length ? told : ['ready']) {
    if (typeof one !== 'string' || one === 'ready' || one.trim().includes('\n')) {
      lines = undefined
      drawings.push(...(one === 'ready' ? ready : [one]))
    } else if (lines) lines.push(one)
    else drawings.push((lines = [one]))
  }
  return drawings.map(levelOf).filter((l) => l.cells.some((row) => row.some((c) => !isEmpty(c))))
}

/** What is wrong with the levels, in words that help to repair them, and those that can be played. */
export function troubleIn(levels: Level[], letters: Record<string, string>): { words: string[]; good: Level[] } {
  const known = Object.entries(letters).map(([l, name]) => `${l} ${name}`).join(', ')
  const words = levels.flatMap((level, n) => {
    const all = level.cells.flat()
    const strange = [...new Set(all.filter((l) => !isEmpty(l) && !letters[l]))]
    const heroes = all.filter((l) => letters[l] === 'hero').length
    return [
      ...(strange.length ? [`Level ${n + 1} has the letter ${strange.map((l) => `"${l}"`).join(' and ')}, and no piece has it. There are: ${known}. Add it to pieces, or draw something else there.`] : []),
      ...(heroes === 1 ? [] : [`Level ${n + 1} has ${heroes || 'no'} hero${heroes > 1 ? 'es' : ''}. Draw exactly one H.`]),
    ]
  })
  return { words, good: levels.filter((l) => l.cells.flat().some((c) => letters[c] === 'hero')) }
}
