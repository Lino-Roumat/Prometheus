// A game as one file that runs anywhere. In Prometheus the kit and the ready pictures are brought by the app, and
// outside nobody would.

import { drawsSprites } from '../panel/libraries'
import { withOurs } from './pictures'

/** Each script of ours, with the libraries it stands for. */
const OURS = { 'game-kit': ['phaser', 'game-kit'], 'ready-sprites': ['ready-sprites'] }
const tag = (name: string) => new RegExp(`<script\\b[^>]*\\bsrc\\s*=\\s*["']?(?:\\./)?${name}\\.js["']?[^>]*>\\s*<\\/script\\s*>`, 'gi')

/** The page with those in it that it counts on. Any other page stays as it is. */
export async function whole(page: string): Promise<string> {
  if (drawsSprites(page)) page = withOurs(page)
  for (const [name, parts] of Object.entries(OURS)) {
    if (page.search(tag(name)) < 0) continue
    const files = await Promise.all(parts.map(async (part) => {
      const answer = await fetch(`/libraries/${part}.js`)
      if (!answer.ok) throw new Error(`${part}: ${answer.status}`)
      return `<script>${await answer.text()}</script>`
    }))
    let put = false
    page = page.replace(tag(name), () => {
      if (put) return ''
      put = true
      return files.join('\n')
    })
  }
  return page
}
