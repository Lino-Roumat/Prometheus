// Walking, made from the one picture there is, so that every sprite can do it: also one somebody drew by hand.

const EMPTY = '.'
const left = (row: string) => row.slice(0, Math.floor(row.length / 2))
const right = (row: string) => row.slice(Math.floor(row.length / 2))
const filled = (row: string) => [...row].some((l) => l !== EMPTY)

/** How many rows its legs have. 0 for one that stands on all of its width, such as a slime. */
function legs(rows: string[], last: number): number {
  let high = 0
  // nothing between the feet
  while (high < 5 && last - high > 0) {
    const row = rows[last - high]!
    const middle = Math.floor(row.length / 2)
    if (row[middle - 1] !== EMPTY || row[middle] !== EMPTY || !filled(left(row)) || !filled(right(row))) break
    high++
  }
  return high
}

/** Four pictures of one walk: it stands, takes a step, stands, and takes the other step. One without legs gets a little
 *  lower with each step. */
export function walk(rows: string[]): string[][] {
  const last = rows.findLastIndex(filled)
  if (last < 3) return [rows, rows, rows, rows]
  const nothing = EMPTY.repeat(rows[0]!.length)
  const high = legs(rows, last)
  if (!high) {
    // the row in the middle goes, and what is above it comes down
    const middle = Math.ceil(last * 0.6)
    const low = [nothing, ...rows.slice(0, middle), ...rows.slice(middle + 1)]
    return [rows, low, rows, low]
  }
  const top = last - Math.max(high, 2) + 1
  const step = (up: (row: string) => string, down: (row: string) => string, isLeft: boolean) => rows.map((row, y) => {
    if (y < top || y > last) return row
    const raised = up(y === last ? nothing : rows[y + 1]!)
    return isLeft ? raised + down(row) : down(row) + raised
  })
  return [rows, step(left, right, true), rows, step(right, left, false)]
}
