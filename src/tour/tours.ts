// What is new in each version, the newest first. How to add one: ARCHITECTURE.md, "The tour of a version".

import type { ComponentType } from 'react'
import type { View } from '../store'
import { text } from '../text'
import { Review } from './review'
import { Earlier } from './earlier'
import { Asking, Saving, Typing } from './skills'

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
  { version: '1.28.1', stops: [{ words: t.review, picture: Review }] },
  { version: '1.28.0', stops: [
    { words: t.skills.type, picture: Typing },
    { words: t.skills.alone, picture: Asking },
    { words: t.skills.page, go: 'skills', at: 'skills' },
    { words: t.skills.own, picture: Saving },
  ] },
  { version: '1.27.1', stops: [{ words: t.preserve, picture: Earlier }] },
]
