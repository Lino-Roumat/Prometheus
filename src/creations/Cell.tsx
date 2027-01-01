import { archiveCreation } from '../archive/state'
import { ICONS, titleOf, whatIs } from '../panel/Card'
import { projectOf } from '../projects/state'
import { openChat, useApp } from '../store'
import { text } from '../text'
import { Icon, type IconName } from '../ui/Icon'
import { usePopup } from '../ui/Popup'
import { IconButton } from '../ui/parts'
import { useOpenMade } from './useOpenMade'
import type { Creation } from './state'
import './creations.css'

const t = text.creations

/** One creation in a list. `project` when that is the list of a project. */
export function Cell({ c, project, onMark }: { c: Creation; project?: string; onMark: (change: { pinned?: boolean; hidden?: boolean }) => Promise<void> }) {
  const menu = usePopup()
  const chat = useApp((s) => s.chats.find((x) => x.id === c.chatId))
  const home = useApp((s) => projectOf(s, c.inFiles))
  const name = titleOf(c.item)
  const { open: openMade, dialog } = useOpenMade()
  const open = () => openMade(c, project)
  const item = (words: string, icon: IconName, act: () => void) => <button type="button" className="item" onClick={act}><Icon name={icon} size={16} />{words}</button>
  return (
    <li onContextMenu={menu.open}>
      {dialog}
      <button type="button" className="creation" aria-label={name} onClick={open}>
        <span className="tile plain"><Icon name={ICONS[c.item.kind]} /></span>
        <b>{name}</b>
        <span className="muted">{!project && home ? home.name : chat?.title}</span>
        <small>
          <span>{[c.play ? text.panel.kinds.app : whatIs(c.item), t.versions(c.item.versions.length), c.inFiles && t.inFiles].filter(Boolean).join(', ')}</span>
          <span>{c.pinned && <Icon name="pin" size={14} />}{text.projects.when(c.at)}</span>
        </small>
      </button>
      <IconButton icon="more" size={18} label={t.more(name)} aria-expanded={menu.shown} onClick={menu.open} />
      {menu.shown && menu.render(<>
        {item(t.open, 'larger', open)}
        {chat && item(t.toChat, 'speech', () => void openChat(c.chatId))}
        {item(c.pinned ? t.unpin : t.pin, 'pin', () => void onMark({ pinned: !c.pinned }))}
        {item(text.archive.put, 'box', () => archiveCreation(name, (hidden) => onMark({ hidden })))}
      </>, name)}
    </li>
  )
}
