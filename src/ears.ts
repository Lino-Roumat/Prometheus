// Parts of the screen that the core asks for something, or that want to hear of something. `store.ts` calls them.

import type { Wanted } from './links/types'
import type { Made, TryOut, TryPage } from './types'

/** Parts of the screen that show which phones may come in. */
export const phoneWatchers = new Set<() => void>()
/** Finds what models made, when one of them asks for it. */
export const makers = new Set<(what: Wanted) => void>()
/** Opens the pages of an answer or a page of a project, to see whether they work. */
export const openers = new Set<(what: TryOut | TryPage | Made) => void>()
