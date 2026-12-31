import type { Swap } from '../panel/edits'

/** The lines that became different, as a change to them. As many lines come along as it takes to find the place. */
export function swapOf(before: string, after: string): Swap | null {
  if (before === after) return null
  const [old, now] = [before.split('\n'), after.split('\n')]
  const least = Math.min(old.length, now.length)
  let from = 0
  while (from < least && old[from] === now[from]) from++
  let end = 0
  while (end < least - from && old.at(-1 - end) === now.at(-1 - end)) end++
  const find = () => old.slice(from, old.length - end)
  const once = () => {
    const lines = find().map((l) => l.trim())
    return lines.some(Boolean) && old.filter((_, at) => lines.every((l, k) => old[at + k]?.trim() === l)).length === 1
  }
  // new lines alone have no place without the one before them
  while (!once()) {
    if (from) from--
    else if (end) end--
    else break
  }
  return { find: find().join('\n'), put: now.slice(from, now.length - end).join('\n') }
}

export const written = ({ find, put }: Swap) => `<<<<<<< SEARCH\n${find}\n=======\n${put}\n>>>>>>> REPLACE`
