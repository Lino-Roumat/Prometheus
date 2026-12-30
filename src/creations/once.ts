interface Made {
  item: { id?: string; versions: { content: string }[] }
  chatId: string
  inFiles?: string
  archived?: boolean
  duplicates?: string[]
}

const plain = (words: string) => words.replace(/\r\n/g, '\n').trim()

/** Keep only IDs after comparing the saved text against its source chat. */
export function matching(candidates: Made[], body: string) {
  const text = plain(body)
  return candidates.filter(c => c.item.versions.some(v => plain(v.content) === text)).map(c => c.item.id!)
}

/** Only an available copy in the same list can stand in for the saved file. */
export function once<T extends Made>(found: T[]): T[] {
  const visible = new Set(found.filter(c => !c.inFiles && !c.archived).map(c => c.item.id))
  const archived = new Set(found.filter(c => !c.inFiles && c.archived).map(c => c.item.id))
  return found.filter(c => {
    if (!c.inFiles) return true
    if (c.duplicates) return !c.duplicates.some(id => (c.archived ? archived : visible).has(id))
    const body = plain(c.item.versions[0]!.content)
    return !found.some(other => !other.inFiles && other.chatId === c.chatId && !!other.archived === !!c.archived &&
      other.item.versions.some(v => plain(v.content) === body))
  })
}
