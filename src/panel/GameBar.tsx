// A page that plays: it can stand still, begin again and fill the screen. While the person points at something in it,
// it stands still too, see core/src/pause.js.

import { useCallback, useEffect, useRef, useState, type RefObject } from 'react'
import { shell } from '../host'
import { text } from '../text'
import { IconButton } from '../ui/parts'
import type { Page } from './page'
import { Share } from './Share'

const t = text.panel.game

/** The window itself has to fill the screen too, or its frame would stay. */
const fill = (on: boolean) => void shell('full_screen', { on }).catch(() => null)

export function useGame(frame: RefObject<HTMLIFrameElement | null>, pointing: boolean) {
  const stage = useRef<HTMLDivElement>(null)
  const [still, setStill] = useState(false)
  const [full, setFull] = useState(false)
  const hold = still || pointing

  const say = useCallback((on: boolean) => frame.current?.contentWindow?.postMessage({ prometheus: { hold: on } }, '*'), [])
  useEffect(() => {
    say(hold)
    // the keys belong to the game again
    if (!hold) frame.current?.focus()
  }, [hold])
  useEffect(() => {
    const box = stage.current
    if (!full || !box) return
    // over all else, without a new place in the page, which would start the game again
    box.popover = 'manual'
    box.showPopover()
    fill(true)
    frame.current?.focus()
    const leave = (e: KeyboardEvent) => e.key === 'Escape' && setFull(false)
    window.addEventListener('keydown', leave)
    return () => {
      window.removeEventListener('keydown', leave)
      box.hidePopover()
      box.popover = null
      fill(false)
    }
  }, [full])
  return {
    stage, still, setStill, full, setFull,
    leave: () => setFull(false),
    opened: () => {
      if (hold) say(true)
      else if (full) frame.current?.focus()
    },
  }
}

export function GameControls({ game: { still, setStill, full, setFull }, again, page: { marks, html }, name }: { game: ReturnType<typeof useGame>; again: () => void; page: Page; name: string }) {
  return (
    <div className="game-controls" role="group">
      <IconButton icon={still ? 'play' : 'pause'} label={still ? t.goOn : t.pause} aria-pressed={still} onClick={() => setStill(!still)} />
      <IconButton icon="redo" label={t.again} onClick={again} />
      {!full && <Share what={{ marks, html }} name={name} button={(p) => <IconButton icon="share" label={text.panel.share.open} {...p} />} />}
      <IconButton icon={full ? 'smaller' : 'full'} label={full ? t.leave : t.full} onClick={() => setFull(!full)} />
    </div>
  )
}
