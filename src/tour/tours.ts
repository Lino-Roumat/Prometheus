// What is new in each version, the newest first. How to add one: ARCHITECTURE.md, "The tour of a version".

import type { ComponentType } from 'react'
import type { View } from '../store'
import { text } from '../text'
import { Doing } from './doing'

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
    version: '1.44.0',
    stops: [
      { words: t.equal, go: 'projects', at: 'projects' },
      { words: t.crafts, go: 'creations', at: 'creations' },
    ],
  },
  {
    version: '1.43.0',
    stops: [
      { words: t.asking, go: 'settings', at: 'asking' },
      { words: t.doing, picture: Doing },
    ],
  },
  {
    version: '1.42.0',
    stops: [
      { words: t.goBack, go: 'settings', at: 'backup' },
      { words: t.levels, go: 'settings', at: 'effort' },
      { words: t.calmer, go: 'settings', at: 'versions' },
      { words: t.instructions, go: 'settings', at: 'instructions' },
    ],
  },
]
