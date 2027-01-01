import { fetched } from '../games/alone'
import { forFingers, keysIn, withTouch } from '../games/touch'
import { withLibraries } from '../panel/libraries'
import { withKept } from '../panel/page'

/** Only the temporary view gets touch controls, not the original game. */
export function phonePage(html: string, touchControls = true) {
  const playable = !touchControls || forFingers(html)
  const missing = fetched(html)
  const touch = playable ? null : withTouch(html, keysIn(html))
  return { page: withKept(withLibraries(touch ?? html), {}), needsTouch: !playable && !touch, missingFiles: missing.files.length > 0 || missing.sites.length > 0 }
}
