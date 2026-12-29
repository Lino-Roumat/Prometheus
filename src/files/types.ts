// Files as the core gives them.

import type { Link } from '../links/types'

export interface FileInfo {
  id: string
  name: string
  kind: 'image' | 'text'
  size: number
  /** For a zip: how many of its files can be read, and how many there are. */
  inside?: [number, number]
  /** How many older versions there are, from before a model changed it. */
  versions?: number
  /** When its words were last changed. Other than before means that there is something new to read. */
  changedAt?: number
  link?: Link
  /** A model wrote it, so it is a craft too. */
  made?: boolean
}

/** What was found in a zip. Of the last two only the names are kept. */
export interface ZipFiles {
  files: { name: string; text: string }[]
  left: string[]
  secret: string[]
}
