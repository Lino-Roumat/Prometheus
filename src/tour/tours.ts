// What is new in each version, the newest first. How to add one: ARCHITECTURE.md, "The tour of a version".

import type { ComponentType } from 'react'
import type { View } from '../store'
import { text } from '../text'
import { OneFile } from './share'
import { Another, Heard } from './sounds'
import { Drawn, Figures } from './sprites'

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
  { version: '1.36.0', stops: [{ words: t.share, picture: OneFile }] },
  { version: '1.35.0', stops: [{ words: t.sounds, picture: Heard }, { words: t.shaped, picture: Another }] },
  { version: '1.34.0', stops: [{ words: t.sprites, picture: Figures }, { words: t.maker, picture: Drawn }] },
]
