/** Keep the first occurrence of the newest version, in its original position. */
export function newest<T extends { item: { id: string }; at: number }>(found: T[]): T[] {
  const best = new Map<string, number>()
  found.forEach(({ item, at }, index) => {
    const previous = best.get(item.id)
    if (previous === undefined || at > found[previous]!.at) best.set(item.id, index)
  })
  return found.filter(({ item }, index) => best.get(item.id) === index)
}
