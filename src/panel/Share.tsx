// A page as one file with everything in it, for friends and for the web. The core makes it, see core/src/games/share.rs.

import { useState, type ReactNode } from 'react'
import { call, shell } from '../host'
import { attempt } from '../store'
import { text } from '../text'
import { Button, Popover } from '../ui/parts'

const t = text.panel.share
const ITCH = 'https://itch.io/game/new'

/** `what` is a page of a chat, or the step that offered one of a project's folder. */
export function Share({ what, name, button, below }: { what: { step: string } | { marks: string; html: string }; name: string; button: (p: { onClick: () => void; 'aria-expanded': boolean }) => ReactNode; below?: boolean }) {
  const [saved, setSaved] = useState(false)
  const save = async () => {
    setSaved(false)
    const whole = await attempt(call<string>('creation_share', { ...what }))
    // false when the person closed the window without saving
    if (whole) setSaved((await attempt(shell<boolean>('save_text', { name, text: whole }))) === true)
  }
  return (
    <Popover title={t.open} className={`share ${below ? 'below' : ''}`} button={button}>
      {() => (
        <section aria-label={t.open}>
          <p>{t.about}</p>
          <Button kind="main" onClick={() => void save()}>{saved ? text.panel.saved : t.save}</Button>
          <p className="muted">{t.online[0]} <button type="button" className="link" onClick={() => void attempt(shell('open_link', { url: ITCH }))}>itch.io</button> {t.online[1]}</p>
        </section>
      )}
    </Popover>
  )
}
