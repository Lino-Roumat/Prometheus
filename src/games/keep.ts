import { chosenEffort, chosenModel } from '../chosen'
import { FILE, isFile } from '../files/item'
import { call } from '../host'
import { isBuilt, type Item } from '../panel/items'
import { answered, attempt, get } from '../store'
import type { OpenChat } from '../types'
import { swapOf, written } from './numbers'

interface Change {
  item: Item
  before: string
  after: string
  /** What stands in the chat as asked, and as answered. */
  asked: string
  said: (swap: string) => string
}

/** Puts something the person did into the code of their game. Prometheus writes it by itself, so it takes no time and
 *  no model has to be there: as an answer in the chat of the game, or as a new version of a file of the project. */
export async function keepIn({ item, before, after, asked, said }: Change): Promise<boolean> {
  if (isFile(item)) {
    const done = await attempt(call('change_file', { id: item.id.slice(FILE.length), before, words: after }).then(() => true))
    return !!done
  }
  const chatId = get().open?.chat.id
  const swap = swapOf(before, after)
  if (!chatId || !swap) return false
  // a file that was built is changed itself, so the answer needs no words for it
  const built = isBuilt(item) ? { id: item.id, before, words: after } : null
  const words = built ? said('').split('\n\n```')[0]! : said(written(swap))
  const open = await attempt(call<OpenChat>('ready', { chatId, text: asked, said: words, built, model: chosenModel(get())?.key ?? null, effort: chosenEffort(get()) }))
  if (open) answered(open)
  return !!open
}
