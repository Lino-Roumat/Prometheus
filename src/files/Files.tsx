import { useState } from 'react'
import { call } from '../host'
import { Card, ICONS, titleOf, whatIs as whatIsMade } from '../panel/Card'
import { useHome } from '../panel/home'
import { isBuilt, isPart, refOf, type Item } from '../panel/items'
import { usePanel } from '../panel/state'
import { projectOf } from '../projects/state'
import { field, value } from '../steps/field'
import { attempt, useApp } from '../store'
import { text } from '../text'
import type { FileInfo, Message, Step } from '../types'
import { Icon, type IconName } from '../ui/Icon'
import { Button } from '../ui/parts'
import { iconOf, whatIs } from './item'
import { changesFile, fileIn, opensFile, versionIn } from './steps'
import '../panel/panel.css'
import './files.css'

const t = text.files
const sum = (steps: Step[], name: string) => steps.reduce((all, s) => all + Number(value(s, name) ?? 0), 0)

/** A file in the list of its project. */
export const FileRow = ({ file, onOpen }: { file: FileInfo; onOpen: () => void }) => (
  <button type="button" className="open-file" aria-label={t.open(file.name)} onClick={onOpen}>
    <Icon name={iconOf(file)} /><span>{file.name}</span>{file.made && <small className="made-here" title={t.madeHere}>{t.craft}</small>}{file.inside && <small>{text.inside(file.inside)}</small>}
  </button>
)

interface Look {
  icon: IconName
  name: string
  about: string
  /** It is what the panel shows. */
  on?: boolean
  gone?: boolean
  sent?: boolean
  onOpen: () => void
  onUndo: (() => void) | null
}

export const FileCard = ({ icon, name, about, on = false, gone = false, sent = false, onOpen, onUndo }: Look) => (
  <div className="file-card">
    <button type="button" className="card" disabled={gone} aria-pressed={on} onClick={onOpen}>
      <Icon name={icon} /><span><b>{name}</b><small>{about}</small></span>
    </button>
    {onUndo && <Button disabled={sent} onClick={onUndo}>{t.undo}</Button>}
  </div>
)

/** What the answer changed, if it did, and the way back. */
function useDone(steps: Step[]) {
  const [sent, setSent] = useState(false)
  const changes = steps.filter(changesFile)
  const undone = changes.length > 0 && changes.every((s) => value(s, 'undone') === true)
  const back = changes.find((s) => value(s, 'back'))
  const undo = async () => {
    setSent(true)
    await attempt(call('undo_step', { id: back!.id }))
    setSent(false)
  }
  const about = undone ? t.undone : changes.length ? t.lines(sum(changes, 'added'), sum(changes, 'removed')) : null
  return { sent, about, undo: back ? () => void undo() : null }
}

/** The same for something a model made, which says so when that was in another chat. `item` is null once this chat no longer shows it. */
function OneMade({ item, version, steps }: { item: Item | null; version: string; steps: Step[] }) {
  const { on, place, found, go } = usePanel()
  const { sent, undo, about } = useDone(steps)
  const ref = refOf(version)
  const home = useHome(item)
  const what = about ?? (item ? whatIsMade(item) : t.goneMade)
  return (
    <FileCard
      icon={item ? ICONS[item.kind] : 'file'} name={item ? titleOf(item) : field(steps[0]!, 'name') ?? ''} about={home ? t.madeIn(home.title, what) : what}
      on={on && !!item && place?.item === item && place.version === found.places.get(ref)?.version} gone={!item} sent={sent}
      onOpen={() => go(ref)} onUndo={undo}
    />
  )
}

/** One file with everything the answer did with it. `file` is null once the project no longer has it. */
function One({ file, steps }: { file: FileInfo | null; steps: Step[] }) {
  const { on, at, show } = usePanel()
  const { sent, undo, about } = useDone(steps)
  return (
    <FileCard
      icon={file ? iconOf(file) : 'file'} name={file?.name ?? field(steps[0]!, 'name') ?? ''} about={file ? about ?? t.kinds[whatIs(file)] : t.gone}
      on={on && at.is === 'file' && at.id === file?.id} gone={!file} sent={sent}
      onOpen={() => show({ is: 'file', id: file!.id, own: true })} onUndo={file ? undo : null}
    />
  )
}

/** What the answer opened or changed of other chats, each with its steps. */
function useMade(steps: Step[]) {
  const { found } = usePanel()
  const all = new Map<string, { item: Item | null; version: string; steps: Step[] }>()
  for (const s of steps) {
    const version = versionIn(s)!
    const item = found.places.get(refOf(version))?.item ?? null
    // one that was taken back is no longer there, and only its name says what it was
    const known = [...all.values()].find((o) => (item && o.item ? o.item === item : field(o.steps[0]!, 'name') === field(s, 'name')))
    if (!known) all.set(version, { item, version, steps: [s] })
    else {
      known.steps.push(s)
      if (item) [known.item, known.version] = [item, version]
    }
  }
  return [...all.values()]
}

/** The pages the answer built or changed in the folder of its chat. They are there as soon as they are written. */
export function Built({ m }: { m: Message }) {
  const { found } = usePanel()
  const refs = found.items.filter((i) => isBuilt(i) && !isPart(i)).flatMap((i) => i.versions.filter((v) => v.messageId === m.id).slice(-1)).map((v) => v.ref)
  return <>{refs.map((ref) => <Card key={ref} at={ref} />)}</>
}

/** The files of the project that the person asked to see, or that the answer changed. They come with the answer, not
 *  while it is still at work, and open beside the chat. */
export function Files({ m }: { m: Message }) {
  const project = useApp((s) => projectOf(s, s.open?.chat.projectId))
  const steps = m.steps.filter(opensFile)
  const made = useMade(steps.filter(versionIn))
  const ids = [...new Set(steps.map(fileIn).filter(Boolean))]
  return <>
    {ids.map((id) => <One key={id} file={project?.files.find((f) => f.id === id) ?? null} steps={steps.filter((s) => fileIn(s) === id)} />)}
    {made.map((o) => <OneMade key={o.version} {...o} />)}
  </>
}
