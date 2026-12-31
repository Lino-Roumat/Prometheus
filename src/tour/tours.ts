// What is new in each version, the newest first. How to add one: ARCHITECTURE.md, "The tour of a version".

import type { ComponentType } from 'react'
import type { View } from '../store'
import { text } from '../text'
import { Built } from './built'
import { Calm } from './calm'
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
    version: '1.53.0',
    stops: [
      { words: t.built, picture: Built },
      { words: t.apart, go: 'projects', at: 'projects' },
    ],
  },
  {
    version: '1.52.0',
    stops: [
      { words: t.calm, picture: Calm },
      { words: t.full, go: 'creations', at: 'creations' },
    ],
  },
  {
    version: '1.51.0',
    stops: [
      { words: t.whole, picture: Whole },
      { words: t.kept, go: 'creations', at: 'creations' },
    ],
  },
]
