interface Made { item: { versions: { content: string }[] }; chatId: string; inFiles?: string }

const plain = (words: string) => words.replace(/\r\n/g, '\n').trim()

/** Something that was saved into a project just as it stands in its chat is still one thing. Once the file says
 *  something else, it is one of its own. */
export function once<T extends Made>(found: T[]): T[] {
  const key = (chatId: string, words: string) => `${chatId}\n${plain(words)}`
  const said = new Set(found.filter((c) => !c.inFiles).flatMap((c) => c.item.versions.map((v) => key(c.chatId, v.content))))
  return found.filter((c) => !c.inFiles || !said.has(key(c.chatId, c.item.versions[0]!.content)))
}
