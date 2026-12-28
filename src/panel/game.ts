// Pages that play. They can be held still and fill the screen, see GameBar.tsx and core/src/pause.js.

import type { Page } from './page'

const DRAWS = /<canvas\b|createElement\(\s*['"]canvas/i
const GOES_ON = /\b(?:requestAnimationFrame|setInterval)\b/
const LISTENS = /(?:\b|on)(?:key(?:down|up|press)|(?:pointer|mouse)(?:down|move)|touchstart)\b/i

/** Made with the kit, or drawn again and again and moved by the person. */
export const isGame = ({ marks, html }: Omit<Page, 'lines'>) =>
  marks.includes('"game-kit"') || (DRAWS.test(html) && GOES_ON.test(html) && LISTENS.test(html))
