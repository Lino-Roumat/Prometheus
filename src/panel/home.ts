import { nameOf } from '../threads/state'
import { useApp } from '../store'
import { text } from '../text'
import type { Chat } from '../types'
import { titleOf } from './Card'
import type { Item } from './items'

/** The other chat something was made in. One that was changed in the words of this chat is its own. */
export function useHome(item: Item | null): Chat | undefined {
  const home = item?.versions.every((v) => v.held) ? item.versions.at(-1)!.held!.home : null
  return useApp((s) => (home && home !== s.open?.chat.id ? s.chats.find((c) => c.id === home) : undefined))
}

/** What to call it in a question, so that a model doesn't take another one with the same name. */
export function useAsked(item: Item): string {
  const home = useHome(item)
  return home ? text.panel.of(titleOf(item), nameOf(home)) : titleOf(item)
}
