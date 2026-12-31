import { useState, type ReactNode } from 'react'
import { listed } from '../archive/listed'
import { archiveChat } from '../archive/state'
import { onPhone } from '../phone/on'
import { MoveDialog } from '../projects/Dialogs'
import { projectOf } from '../projects/state'
import { canOpenBeside, openBeside } from '../split/state'
import { useApp } from '../store'
import { text } from '../text'
import type { Chat } from '../types'
import { Icon, type IconName } from '../ui/Icon'
import { usePopup } from '../ui/Popup'
import { Ask, Button, Dialog } from '../ui/parts'
import { changeChat, deleteChat } from './change'

const t = text.side

/** On a phone there is no room to write in the row itself. */
function RenameDialog({ chat, onClose }: { chat: Chat; onClose: () => void }) {
  return (
    <Dialog title={text.phone.rename} onClose={onClose} typing>
      <form onSubmit={(e) => {
        e.preventDefault()
        const title = String(new FormData(e.currentTarget).get('title')).trim()
        if (title && title !== chat.title) void changeChat(chat.id, { title })
        onClose()
      }}>
        <h2>{text.phone.rename}</h2>
        <label className="field">{t.name}<input name="title" autoFocus maxLength={120} defaultValue={chat.title} onFocus={(e) => e.target.select()} /></label>
        <div className="actions">
          <Button onClick={onClose}>{text.cancel}</Button>
          <Button kind="main" type="submit">{text.save}</Button>
        </div>
      </form>
    </Dialog>
  )
}

/** What can be done with a chat, from its row in a list or from its own page. */
export function useChatMenu(chat: Chat, rename?: () => void) {
  const menu = usePopup()
  const [open, setOpen] = useState<'name' | 'delete' | 'move' | null>(null)
  const canMove = useApp((s) => listed(s).projects.length > 0)
  const beside = useApp((s) => canOpenBeside(s, chat))
  const project = useApp((s) => projectOf(s, chat.projectId)?.name)
  const close = () => setOpen(null)
  const item = (name: string, icon: IconName, act: () => void, danger = false) => (
    <button type="button" className={danger ? 'item danger' : 'item'} onClick={act}><Icon name={icon} size={onPhone ? 20 : 16} />{name}</button>
  )
  const content: ReactNode = (
    <>
      {menu.shown && menu.render(<>
        {beside && item(text.split.open, 'beside', () => void openBeside(chat.id))}
        {item(t.rename, 'pen', () => (onPhone || !rename ? setOpen('name') : rename()))}
        {item(chat.pinned ? t.unpin : t.pin, 'pin', () => void changeChat(chat.id, { pinned: !chat.pinned }))}
        {canMove && item(text.projects.move, 'projects', () => setOpen('move'))}
        {item(chat.archived ? text.archive.back : text.archive.put, 'box', () => void archiveChat(chat, !chat.archived))}
        {item(t.remove, onPhone ? 'bin' : 'close', () => setOpen('delete'), true)}
      </>, chat.title, [project, text.projects.when(chat.updatedAt)].filter(Boolean).join(', '))}
      {open === 'name' && <RenameDialog chat={chat} onClose={close} />}
      {open === 'move' && <MoveDialog chat={chat} onMove={(projectId) => void changeChat(chat.id, { projectId })} onClose={close} />}
      {open === 'delete' && <Ask title={t.removeAsk} about={t.removeAbout(chat.title, chat.folder)} yes={t.remove} onYes={() => void deleteChat(chat)} onClose={close} />}
    </>
  )
  return { ...menu, content }
}
