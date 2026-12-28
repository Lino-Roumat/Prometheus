// The person's own pictures in a page. A model only writes the name that a picture had when it was given to the chat.
// The sealed page can't fetch anything, so the picture itself takes the place of its name.

import { call } from '../host'
import type { Page } from './page'

const NAMED = /(["'`(])([^"'`\n<>()]{1,200}\.(?:png|jpe?g|gif|webp))(?=["'`)])/gi

/** `messageId` is the answer the page stands in. The lines of the page keep their numbers. */
export async function withOwn(page: Page, messageId: string): Promise<Page> {
  const names = [...new Set([...page.html.matchAll(NAMED)].map(([, , name]) => name!))].slice(0, 50)
  if (!names.length) return page
  const found = await call<Record<string, string>>('creation_pictures', { id: messageId, names }).catch(() => ({}) as Record<string, string>)
  // the name stays behind it, so that a game can still say what it shows
  return { ...page, html: page.html.replace(NAMED, (all, before: string, name: string) => (Object.hasOwn(found, name) ? `${before}${found[name]}#${encodeURIComponent(name).replace(/'/g, '%27')}` : all)) }
}
