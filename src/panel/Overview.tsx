import { talk } from '../chat/talk'
import { iconOf } from '../files/item'
import { shell } from '../host'
import { onPhone } from '../phone/on'
import { attempt, useApp } from '../store'
import { text } from '../text'
import { Icon } from '../ui/Icon'
import { siteOf } from '../web/sources'
import { useKnownSources } from '../web/state'
import { ICONS, titleOf, whatIs } from './Card'
import { kindOf } from './contents'
import { isPart } from './items'
import { readParts } from './pointed'
import { Group, Row } from './rows'
import { toggle, useContents, usePanel, useVersions } from './state'

const t = text.panel
/** Everything in the chat, to find it again. */
export function Overview({ hidesChat }: { hidesChat: () => boolean }) {
  const { found, show, go } = usePanel()
  const { questions, files, changed } = useContents()
  const sources = useKnownSources()
  const versions = useVersions()
  const chat = useApp((s) => s.open?.chat.id) ?? ''
  const folder = useApp((s) => s.open?.chat.folder)
  const items = found.items.filter((i) => !isPart(i)).sort((a, b) => b.versions.at(-1)!.at - a.versions.at(-1)!.at)

  const toQuestion = (id: string) => {
    // in a small window the panel lies over the chat
    if (hidesChat()) toggle()
    requestAnimationFrame(() => talk.get(chat)?.(id))
  }
  return (
    <div className="panel-all" tabIndex={-1}>
      <Group title={t.made} rows={items.map((i) => {
        const last = i.versions.at(-1)!
        const about = last.live ? t.writing(whatIs(i)) : t.versionsOf(whatIs(i), versions ? i.versions.length : 1)
        return <Row key={i.versions[0]!.ref} icon={<Icon name={ICONS[i.kind]} />} name={titleOf(i)} about={about} onClick={() => go(last.ref)} />
      })} />
      <Group title={folder ? t.inFolder : t.changed} rows={[folder && !onPhone && (
        <Row key="folder" icon={<Icon name="folder" />} name={t.openFolder} about={folder} onClick={() => void attempt(shell('open_folder', { id: chat }))} />
      ), ...changed.map((f) => (
        <Row key={f.path} icon={<Icon name="pen" />} name={f.path.split('/').pop()!} hint={f.path} about={t.times(text.agent.changes.kinds[kindOf(f)], f.times.length)} onClick={() => show({ is: 'change', path: f.path })} />
      ))].filter(Boolean)} />
      <Group title={t.files} rows={files.map((f) => (
        <Row key={f.id} icon={<Icon name={iconOf(f)} />} name={f.name} about={f.inside && text.inside(f.inside)} onClick={() => show({ is: 'file', id: f.id })} />
      ))} />
      <Group title={t.web} rows={sources.map((s) => (
        <Row key={s.n} icon={<Icon name="globe" />} name={s.title} about={siteOf(s.url)} hint={s.url} onClick={() => void attempt(shell('open_link', { url: s.url }))} />
      ))} />
      <Group every title={t.questions} rows={questions.map((q) => (
        <Row key={q.id} name={readParts(q.body).words.trim().split('\n')[0] || q.files.map((f) => f.name).join(', ')} onClick={() => toQuestion(q.id)} />
      ))} />
    </div>
  )
}
