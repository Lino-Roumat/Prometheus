// What is new in each version, the newest first. How to add one: ARCHITECTURE.md, "The tour of a version".

import type { ComponentType } from 'react'
import type { View } from '../store'
import { text } from '../text'
import { Played } from './played'
import { Whole } from './whole'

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
  {
    version: '1.51.0',
    stops: [
      { words: t.whole, picture: Whole },
      { words: t.kept, go: 'creations', at: 'creations' },
    ],
  },
  {
    version: '1.50.1',
    stops: [{ words: t.buttons, picture: Played }],
  },
  {
    version: '1.50.0',
    stops: [
      { words: t.scan, go: 'home', at: 'plus' },
      { words: t.documents, go: 'creations', at: 'creations' },
      { words: t.moreSearch, go: 'settings', at: 'backup-search' },
    ],
  },
]
