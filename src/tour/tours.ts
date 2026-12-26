// What is new in each version, the newest first. How to add one: ARCHITECTURE.md, "The tour of a version".

import type { ComponentType } from 'react'
import type { View } from '../store'
import { text } from '../text'
import { Reviewing } from './agent'
import { Doing, Newest, Removing, Talking } from './fixes'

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
  { version: '1.27.0', stops: [{ words: t.recovery, go: 'settings', at: 'backup' }] },
  { version: '1.26.0', stops: [{ words: t.work, picture: Reviewing }] },
  { version: '1.25.3', stops: [
    { words: t.fixes.doing, picture: Doing },
    { words: t.fixes.remove, picture: Removing },
    { words: t.fixes.newest, picture: Newest },
    { words: t.fixes.talk, picture: Talking },
  ] },
]
