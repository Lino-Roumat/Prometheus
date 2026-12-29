import { useState } from 'react'
import { archiveProject } from '../archive/state'
import { text } from '../text'
import type { Project } from '../types'
import { Icon } from '../ui/Icon'
import { IconButton, Popover } from '../ui/parts'
import { DeleteProject, ProjectDialog } from './Dialogs'
import { saveProject } from './state'

const t = text.projects

/** What can be done with a project as a whole. */
export function ProjectMenu({ project: p }: { project: Project }) {
  const [open, setOpen] = useState<'name' | 'delete' | null>(null)
  return (
    <>
      <Popover title={p.name} className="project-menu below" button={(b) => <IconButton icon="more" label={t.more(p.name)} {...b} />}>
        {(close) => (
          <>
            <button type="button" className="item" onClick={() => { close(); setOpen('name') }}><Icon name="pen" size={16} />{t.rename}</button>
            <button type="button" className="item" onClick={() => { close(); void saveProject(p.id, { pinned: !p.pinned }) }}><Icon name="pin" size={16} />{p.pinned ? t.unpin : t.pin}</button>
            <button type="button" className="item" onClick={() => { close(); void archiveProject(p, !p.archived) }}><Icon name="box" size={16} />{p.archived ? text.archive.back : text.archive.put}</button>
            <button type="button" className="item danger" onClick={() => { close(); setOpen('delete') }}><Icon name="close" size={16} />{t.remove}</button>
          </>
        )}
      </Popover>
      {open === 'name' && <ProjectDialog old={p} onClose={() => setOpen(null)} />}
      {open === 'delete' && <DeleteProject project={p} onClose={() => setOpen(null)} />}
    </>
  )
}
