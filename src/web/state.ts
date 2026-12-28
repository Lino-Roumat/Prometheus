import { useMemo } from 'react'
import { told } from '../steps/say'
import { useApp } from '../store'
import type { Message, WebSource } from '../types'
import { available } from './history'
import { lookedUp, named, pages } from './sources'

const NONE: WebSource[] = []

/** Only the overview can use pages found anywhere in the chat. */
export const useKnownSources = (through?: string) =>
  useApp(s => s.open ? available(s.open.messages, through) : NONE)

export function useSources(m: Message): WebSource[] {
  const all = useKnownSources(m.id)
  return useMemo(() => all.length ? named(told(m).answer, all, pages(lookedUp(m))) : NONE, [m, all])
}
