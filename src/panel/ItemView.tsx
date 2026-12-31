import { useEffect, useMemo, useRef, useState, type ReactNode } from 'react'
import { useFull } from './full'
import { isGame } from '../games/pictures'
import { Share } from '../games/Share'
import { SoundMaker } from '../games/SoundMaker'
import { SpriteMaker } from '../games/SpriteMaker'
import { AddTouch } from '../games/AddTouch'
import { forFingers } from '../games/touch'
import { whole } from '../games/alone'
import { formats } from '../text/formats'
import { base64 } from '../chat/files'
import { app, newer } from '../phone/app'
import { shell } from '../host'
import { onPhone } from '../phone/on'
import { attempt } from '../store'
import { text } from '../text'
import { Button, CopyButton, IconButton, Pick, Dialog } from '../ui/parts'
import { titleOf } from './Card'
import { usePanel, useVersions, type Way } from './state'
import { ChangeBar, usePointing } from './ChangeBar'
import { CodeView } from './CodeView'
import { halfPage } from './half'
import type { Item } from './items'
import { fileName, writtenPage } from './page'
import { PageView } from './PageView'

const t = text.panel
const MAKERS = { sprites: SpriteMaker, sounds: SoundMaker }

function SaveButton({ item, content, finished }: { finished: boolean; item: Item; content: string }) {
  const [done, setDone] = useState(false)
  useEffect(() => {
    if (!done) return
    const timer = setTimeout(() => setDone(false), 1500)
    return () => clearTimeout(timer)
  }, [done])
  // false when the person closed the window without saving
  const write = async () => shell<boolean>('save_text', { name: fileName(item, titleOf(item)), text: await whole(content) })
  const [choosing, choose] = useState(false)
  const [busy, setBusy] = useState(false)
  const [failed, setFailed] = useState(false)
  const save = async (format?: 'pdf' | 'docx') => {
    setFailed(false)
    if (!format) return setDone((await attempt(write())) === true)
    setBusy(true)
    try {
      const { pdf, word } = await import('./document')
      const blob = await (format === 'pdf' ? pdf(content) : word(content))
      if (blob.size > 12 * 1024 * 1024) throw RangeError()
      const name = fileName(item, titleOf(item)).replace(/\.(md|markdown)$/i, '') + '.' + format
      setDone(await shell<boolean>('save_text', { name, text: await base64(blob), binary: true }))
    } catch {
      setFailed(true)
    } finally {
      setBusy(false)
    }
  }
  if (finished && item.kind === 'document' && !(app && newer('1.50.0', app.version))) return <>
    <IconButton icon={done ? 'check' : 'save'} disabled={busy} label={done ? t.saved : t.save} onClick={() => void save()} />
    <IconButton icon="down" disabled={busy} label={formats.more} onClick={() => choose(true)} />
    {choosing && <Dialog title={formats.more} onClose={() => choose(false)}>
      <h2>{formats.more}</h2>
      {(['docx', 'pdf'] as const).map(format =>
        <Button key={format} onClick={() => { choose(false); void save(format) }}>{formats[format]}</Button>)}
      <Button onClick={() => choose(false)}>{text.cancel}</Button>
    </Dialog>}
    {failed && <small role="alert">{formats.failed}</small>}
  </>
  return <IconButton icon={done ? 'check' : 'save'} label={done ? t.saved : t.save} onClick={() => void save()} />
}

/** The arrows that lead to older versions, unless the person has hidden them. */
export function Versions({ at, count, go, label = t.versions, older = t.older, newer = t.newer }: { at: number; count: number; go: (n: number) => void; label?: string; older?: string; newer?: string }) {
  const shown = useVersions()
  if (count < 2 || !shown) return null
  return (
    <div className="versions" role="group" aria-label={label}>
      <IconButton icon="left" size={16} label={older} disabled={at === 0} onClick={() => go(at - 1)} />
      <span>{t.count(at + 1, count)}</span>
      <IconButton icon="right" size={16} label={newer} disabled={at === count - 1} onClick={() => go(at + 1)} />
    </div>
  )
}

const WAYS: [Way, string][] = [['page', t.views.page], ['code', t.views.code]]

interface View {
  /** What a page may be made of besides itself. */
  items: Item[]
  item: Item
  /** Which of the versions in `item` is shown. */
  version: number
  /** The same for the person, who may choose from more of them. */
  at: number
  count: number
  go: (n: number) => void
  /** It can be changed from here. */
  can: boolean
  /** False for what is only the words of something else, such as a PDF. */
  saves?: boolean
  /** The line on top, with its name and what can be done with it. */
  head: (title: string, buttons: ReactNode) => ReactNode
  /** How a change is going. */
  note?: ReactNode
  /** What is read, when it is nothing that runs. */
  children: ReactNode
}

/** One thing and all that can be done with it: something a model wrote, or a file of the person. */
export function ItemView({ items, item, version, at, count, go, can, saves = true, head, note, children }: View) {
  const v = item.versions[version]!
  const title = titleOf(item)
  const runs = item.kind === 'web' || item.kind === 'diagram'
  const { box, full, enter, exit } = useFull()
  const { way: chosen, choose } = usePanel()
  // while it is written that is the code, and then what became of it, until the person chooses
  const way: Way = !runs ? 'code' : chosen ?? (v.live ? 'code' : 'page')
  const pointing = usePointing(item, v.content, way === 'code')
  // once it was opened it goes on behind the code, or a game would begin again each time
  const opened = useRef<string | null>(null)
  if (way === 'page') opened.current = v.content
  const soFar = at === count - 1 && item.changing ? item.soFar : null
  const code = soFar?.content ?? v.content
  const drawn = useMemo(() => runs && v.live && way === 'page' && !!halfPage(items, item, version), [runs, items, item, version, way])
  const game = item.kind === 'web' && isGame(v.content)
  const [makes, setMakes] = useState<keyof typeof MAKERS | null>(null)
  const Maker = makes && MAKERS[makes]
  const page = useMemo(() => (game ? writtenPage(items, item, version) : ''), [game, items, item, version])
  const [shares, setShares] = useState(false)
  return (
    <>
      {head(title, (
        <>
          <Versions at={at} count={count} go={go} />
          {can && <IconButton icon="point" label={pointing.on ? t.point.close : t.point.open} aria-pressed={pointing.on} onClick={() => pointing.turn(!pointing.on)} />}
          {can && game && <>
            <IconButton icon="sprite" label={text.sprites.open} onClick={() => setMakes('sprites')} />
            <IconButton icon="sound" label={text.sounds.open} onClick={() => setMakes('sounds')} />
          </>}
          {/* a phone has no room for all of them, and nobody writes a game there */}
          {!(onPhone && game) && <CopyButton value={v.content} label={text.copy} />}
          {saves && (game ? <IconButton icon="share" label={text.share.open} onClick={() => setShares(true)} /> : <SaveButton finished={!v.live && !v.cut && !item.changing} key={v.ref} item={item} content={v.content} />)}
        </>
      ))}
      {at < count - 1 && <div className="panel-note"><span>{t.isOlder}</span><Button onClick={() => go(count - 1)}>{t.toLatest}</Button></div>}
      {v.cut && <div className="panel-note"><span>{t.cutAbout}</span></div>}
      {note}
      {onPhone && can && game && !v.live && !forFingers(page) && <div className="panel-note"><span>{text.share.keysHere}</span><AddTouch item={item} code={v.content} page={page} title={title} /></div>}
      {runs && (
        <div className="panel-ways">
          <Pick label={t.view} value={way} options={WAYS} onPick={choose} />
          <small>{way === 'page' ? drawn && t.drawn : v.live ? t.line(code.split('\n').length) : soFar && t.lineThere(Math.max(soFar.from + 1, soFar.to))}</small>
          <IconButton className="enter-full" icon="larger" label={t.larger} onClick={enter} />
        </div>
      )}
      {runs ? (
        <div ref={box} className="panel-both">
          {opened.current === v.content && <div inert={way === 'code'}><PageView items={items} item={item} version={version} title={title} repairs={at === count - 1 && (can || v.cut || item.changing)} pointing={pointing} /></div>}
          {way === 'code' && <div ref={pointing.box}><CodeView code={code} at={soFar} language={item.language} live={v.live || !!soFar} /></div>}
        </div>
      ) : <div ref={pointing.box} className="panel-piece">{children}</div>}
      {runs && full && <IconButton autoFocus className="leave-full" icon="smaller" label={t.exitFull} onClick={exit} />}
      {Maker && <Maker item={item} code={v.content} title={title} onClose={() => setMakes(null)} />}
      {shares && <Share item={item} code={v.content} page={page} title={title} can={can} onClose={() => setShares(false)} />}
      {can && pointing.on && <ChangeBar item={item} pointing={pointing} />}
    </>
  )
}
