// What is new in each version, the newest first. How to add one: ARCHITECTURE.md, "The tour of a version".

import type { ComponentType } from 'react'
import type { View } from '../store'
import { text } from '../text'
import { Fetching, Listing, Reading, Searching, Trying } from './agent'
import { Shared } from './sharing'

const t = text.tour

export interface Stop {
  /** Its title, and a sentence or two. */
  words: readonly [string, string]
  /** The page it opens. */
  go?: Exclude<View, 'chat' | 'project'>
  /** The part of the app it points at: the one with this name in `data-tour`. */
  at?: string
  /** What it shows when the part isn't there for everybody. Made of the app's own parts. */
  picture?: ComponentType
}

export interface Tour {
  version: string
  stops: Stop[]
}

export const tours: Tour[] = [
  { version: '1.25.0', stops: [
    { words: t.tries.page, picture: Trying },
    { words: t.tries.list, picture: Listing },
    { words: t.tries.quick, picture: Fetching },
  ] },
  { version: '1.24.0', stops: [
    { words: t.agent.read, picture: Reading },
    { words: t.agent.find, picture: Searching },
  ] },
  { version: '1.23.0', stops: [
    { words: t.links.shared, picture: Shared },
    { words: t.links.plus, go: 'home', at: 'plus' },
  ] },
]
