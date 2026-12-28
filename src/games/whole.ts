// A game as one file that runs anywhere. In Prometheus the kit is brought by the app, and outside nobody would.

const KIT = /<script\b[^>]*\bsrc\s*=\s*["']?(?:\.\/)?game-kit\.js["']?[^>]*>\s*<\/script\s*>/gi

/** The page with the kit in it, when it counts on it. Any other page stays as it is. */
export async function whole(page: string): Promise<string> {
  if (page.search(KIT) < 0) return page
  const files = await Promise.all(['phaser', 'game-kit'].map(async (name) => {
    const answer = await fetch(`/libraries/${name}.js`)
    if (!answer.ok) throw new Error(`${name}: ${answer.status}`)
    return `<script>${await answer.text()}</script>`
  }))
  let put = false
  return page.replace(KIT, () => {
    if (put) return ''
    put = true
    return files.join('\n')
  })
}
