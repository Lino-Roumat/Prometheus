// Gives a game to others: as one file that opens in any browser, and with a few steps to put it online.

import { useEffect, useMemo, useState } from 'react'
import { draw } from '../../libraries/sprites'
import { colourOf } from '../../libraries/sprites/colours'
import { shell } from '../host'
import type { Item } from '../panel/items'
import { fileName } from '../panel/page'
import { attempt } from '../store'
import { text } from '../text'
import { Button, Dialog, IconButton } from '../ui/parts'
import { alone, fetched } from './alone'
import './games.css'
import { drawingOf, madeIn, usesIn } from './pictures'
import { AddTouch } from './AddTouch'
import { forFingers } from './touch'

const t = text.share
const SITE = 'https://itch.io'

/** The hero, or whoever else is drawn, as the small picture in the tab of a browser. */
function iconOf(code: string): string {
  const uses = usesIn(code), made = madeIn(code)
  for (const use of [uses.find((u) => u.name === 'hero'), ...uses]) {
    const drawing = use && drawingOf(use.look, made)
    if (drawing) return draw(drawing, drawing.rows, colourOf(drawing.colour)).toDataURL()
  }
  return ''
}

/** `code` is what the model wrote, and `page` the same with the other files it is made of. */
export function Share({ item, code, page, title, can, onClose }: { item: Item; code: string; page: string; title: string; can: boolean; onClose: () => void }) {
  const [file, setFile] = useState<string | null>(null)
  const [saved, setSaved] = useState(false)
  useEffect(() => void attempt(alone(page, { title, icon: iconOf(page) })).then((all) => all && setFile(all)), [page, title])
  const { sites, files } = useMemo(() => fetched(page), [page])
  // false when the person closed the window without saving
  const save = async () => setSaved((await attempt(shell<boolean>('save_text', { name: fileName(item, title), text: file! }))) === true)
  return (
    <Dialog title={t.open} onClose={onClose} className="share">
      <header><div><h2>{t.open}</h2><p className="muted">{t.about}</p></div><IconButton icon="close" label={text.close} onClick={onClose} /></header>
      <section>
        <h3>{t.file}</h3>
        <p>{t.fileAbout} {!sites.length && !files.length && t.offline}</p>
        {sites.length > 0 && <p className="cannot">{t.sites(sites)}</p>}
        {files.length > 0 && <p className="cannot">{t.files(files)}</p>}
        <div className="share-row">
          <Button kind="main" disabled={!file} onClick={() => void save()}>{saved ? t.saved : t.save}</Button>
          {file && <span className="muted">{t.size(new Blob([file]).size)}</span>}
        </div>
      </section>
      <section>
        <h3>{t.online}</h3>
        <p>{t.onlineAbout}</p>
        <ol>{t.steps.map((s) => <li key={s}>{s}</li>)}</ol>
        <div className="share-row"><Button onClick={() => void attempt(shell('open_link', { url: SITE }))}>{t.site}</Button></div>
        {!forFingers(page) && <div className="share-keys"><p className="cannot">{t.keys}</p>{can && <AddTouch item={item} code={code} page={page} title={title} onDone={onClose} />}</div>}
      </section>
    </Dialog>
  )
}
