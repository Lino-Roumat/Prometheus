// What is new in each version, the newest first. How to add one: ARCHITECTURE.md, "The tour of a version".

import type { ComponentType } from 'react'
import type { View } from '../store'
import { text } from '../text'
import { Allow } from './allow'
import { Asks } from './asks'
import { Coach, Sliders } from './games'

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
  { version: '1.30.0', stops: [{ words: t.game, at: 'game', go: 'creations' }, { words: t.sliders, picture: Sliders }, { words: t.coach, picture: Coach }] },
  { version: '1.28.5', stops: [{ words: t.drafts, at: 'plus', go: 'home' }] },
  { version: '1.28.4', stops: [{ words: t.allow, picture: Allow }, { words: t.asks, picture: Asks }] },
]
