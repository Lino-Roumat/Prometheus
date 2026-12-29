import { AwayProject } from '../archive/AwayBar'
import { Composer } from '../chat/Composer'
import { Made } from '../creations/Made'
import { FilePage } from '../files/FilePage'
import { onPhone } from '../phone/on'
import { Apps } from '../play/Apps'
import { set, useApp } from '../store'
import { text } from '../text'
import { Threads } from '../threads/Threads'
import type { Project } from '../types'
import { ProjectAbout } from './About'
import { LookButton } from './Picture'
import { ProjectMenu } from './ProjectMenu'
import { projectOf, saveProject } from './state'

export function ProjectName({ project: p }: { project: Project }) {
  return (
    <div className="project-name">
      <LookButton look={p} onPick={(l) => void saveProject(p.id, l)} />
      <div><h1>{p.name}</h1>{p.about && <p className="muted">{p.about}</p>}</div>
      {!onPhone && <ProjectMenu project={p} />}
    </div>
  )
}

/** The message box on the page of a project. Each question begins a conversation of its own. */
export const Begin = ({ project: p }: { project: Project }) => <Composer key={p.id} projectId={p.id} placeholder={text.threads.newPlaceholder} />

/** What stands by that box: how conversations work here, until there is one, or that they don't hear of each other. */
export function useBeginAbout(id: string | undefined): string | null {
  const begun = useApp((s) => s.chats.some((c) => c.projectId === id))
  const across = useApp((s) => s.settings.lookAcross !== false)
  return !across ? text.memory.acrossOff : begun ? null : text.threads.newAbout
}

/** Everything in one project: its conversations, what was made in them, and what the models know about it. */
export function ProjectPage() {
  const p = useApp((s) => projectOf(s, s.projectId))
  const about = useBeginAbout(p?.id)
  const file = useApp((s) => p?.files.find((f) => f.id === s.fileId))
  if (!p) return null
  if (file) return <FilePage project={p} file={file} />
  return (
    <div className="project">
      <AwayProject project={p} />
      <div className="project-page">
        <ProjectName project={p} />
        <div className="project-ask">
          <Begin project={p} />
          {about && <p className="muted">{about}</p>}
        </div>
        <div className="project-parts">
          <div><Threads key={p.id} project={p} /><Apps key={`apps:${p.id}`} project={p} /><Made key={`made:${p.id}`} project={p} /></div>
          <aside className="about" aria-label={text.projects.side}><ProjectAbout key={p.id} project={p} onOpen={(id) => set({ fileId: id })} /></aside>
        </div>
      </div>
    </div>
  )
}
