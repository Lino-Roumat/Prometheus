// What is new in each version, the newest first. How to add one: ARCHITECTURE.md, "The tour of a version".

import type { ComponentType } from 'react'
import type { View } from '../store'
import { text } from '../text'
import { ActivityPicture, UsagePicture } from './activityUsage'
import { Timeline } from './timeline'
import { Continuation } from './continuation'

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
    version: '1.55.3',
    stops: [
      { words: t.oneActivity, picture: ActivityPicture },
      { words: t.oneUsage, picture: UsagePicture },
    ],
  },
  {
    version: '1.55.2',
    stops: [{ words: t.continuation, picture: Continuation }],
  },
  {
    version: '1.55.1',
    stops: [{ words: t.timeline, picture: Timeline }],
  },
]
