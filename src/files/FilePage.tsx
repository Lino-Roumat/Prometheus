import { useBack } from '../phone/back'
import { get, goTo, set, useApp } from '../store'
import { text } from '../text'
import type { FileInfo, Project } from '../types'
import { IconButton } from '../ui/parts'
import { FileView } from './FileView'
import '../panel/panel.css'

const close = () => (get().fromCreations ? goTo('creations') : set({ fileId: null }))

/** A file of a project in the place of the project's page, where there is no chat beside it. */
export function FilePage({ project, file }: { project: Project; file: FileInfo }) {
  const listed = useApp((s) => s.fromCreations)
  useBack(true, close)
  return (
    <div className="beside">
      <section className="panel wide" aria-label={file.name}>
        <FileView
          key={file.id} file={file} all={project.files} can={false}
          head={(title, buttons) => <header><IconButton icon="back" label={listed ? text.creations.back : text.creations.backTo(project.name)} onClick={close} /><h2 title={title}>{title}</h2>{buttons}</header>}
        />
      </section>
    </div>
  )
}
