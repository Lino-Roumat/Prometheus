import { useEffect, useRef, useState } from 'react'
import { ICONS } from '../panel/Card'
import type { Kind } from '../panel/find'
import { refOf } from '../panel/items'
import { usePanel } from '../panel/state'
import { attempt, openChat, useApp } from '../store'
import { call } from '../host'
import { text } from '../text'
import type { FileInfo } from '../types'
import { Icon, type IconName } from '../ui/Icon'
import { Dialog, IconButton } from '../ui/parts'

const iconOf = ({ link }: FileInfo): IconName => (link?.chat ? 'speech' : link ? ICONS[link.kind as Kind] : 'file')

export function FileChip({ file, sent, onRemove, onOpen }: { file: FileInfo; sent?: boolean; onRemove?: () => void; onOpen?: () => void }) {
  const thumbnail = useRef<HTMLButtonElement>(null)
  const close = () => {
    setLarge(false)
    requestAnimationFrame(() => thumbnail.current?.focus())
  }
  const [large, setLarge] = useState(false)
  const [src, setSrc] = useState<string | null>(null)
  useEffect(() => {
    if (file.kind === 'image') void attempt(call<string>('picture', { id: file.id })).then(setSrc)
  }, [file])
  const words = <><Icon name={iconOf(file)} /><span>{file.name}</span>{file.inside && <small>{text.inside(file.inside)}</small>}</>
  if (onOpen) return <button type="button" className="chip" aria-label={text.links.open(file.name)} title={file.name} onClick={onOpen}>{words}</button>
  if (sent && src) return <>
    <button ref={thumbnail} type="button" className="chip image" aria-label={text.links.open(file.name)} onClick={() => setLarge(true)}>
      <img src={src} alt={file.name} />
    </button>
    {large && <Dialog title={file.name} className="sent-picture" onClose={close}>
      <IconButton icon="close" label={text.close} onClick={close} />
      <img src={src} alt={file.name} />
    </Dialog>}
  </>
  return (
    <span className={`chip ${file.kind}`} title={file.name}>
      {src ? <img src={src} alt={file.name} /> : words}
      {onRemove && <IconButton icon="close" size={14} label={text.box.remove(file.name)} onClick={onRemove} />}
    </span>
  )
}

/** A file of a question that was sent. What was linked leads to where it is. */
export function SentChip({ file }: { file: FileInfo }) {
  const { found, go } = usePanel()
  const { creation, chat } = file.link ?? {}
  const there = useApp((s) => !!chat && s.chats.some((c) => c.id === chat))
  const ref = refOf(file.id)
  const open = there ? () => void openChat(chat!) : creation && found.places.has(ref) ? () => go(ref) : undefined
  return <FileChip sent file={file} onOpen={open} />
}
