import { useEffect, useState, type ReactNode } from 'react'
import { ModelList } from '../chat/ModelMenu'
import { call, shell } from '../host'
import { SCALE, usualModel } from '../chosen'
import { attempt, goTo, renew, saveSetting, useApp } from '../store'
import { text } from '../text'
import { takeTour } from '../tour/state'
import type { AskFirst } from '../types'
import { Icon } from '../ui/Icon'
import { ProgramSettings } from '../agent/Programs'
import { GitHubSettings } from '../github/GitHubSettings'
import { Button, OnPc, Pick, Popover, Switch } from '../ui/parts'
import { MemorySettings } from '../memory/MemorySettings'
import { WebSettings } from '../web/WebSettings'
import { onPhone } from '../phone/on'
import { ThisPhone } from '../phone/ThisPhone'
import { Instructions } from './Instructions'
import { LocalMemorySize } from './LocalMemory'
import { PhoneSettings } from './Phones'
import { Recovery } from './Recovery'
import { Updates } from './Updates'
import { Sources } from './Sources'

const t = text.settings

export function Row({ name, about, lead, tour, children }: { name: string; about: ReactNode; lead?: ReactNode; tour?: string; children?: ReactNode }) {
  return (
    <div className="setting" role="group" aria-label={name} data-tour={tour}>
      {lead}
      <div><b>{name}</b><span className="muted">{about}</span></div>
      {children}
    </div>
  )
}

/** `part` is what an answer calls it that leads here. */
function Section({ part, name, about, children }: { part: string; name: string; about?: string; children: ReactNode }) {
  return (
    <section id={`settings-${part}`} aria-label={name}>
      <div className="section-title"><h2>{name}</h2>{about && <p className="muted">{about}</p>}</div>
      <div className="rows">{children}</div>
    </section>
  )
}

function NewChats() {
  const settings = useApp((s) => s.settings)
  const model = useApp(usualModel)
  const name = model && (settings.aliases?.[model.key] || model.name)
  return (
    <>
      <Row name={t.model} about={t.modelAbout}>
        <Popover title={text.phone.modelTitle} className="model-menu below" button={(p) => <Button {...p}>{name ?? text.box.noModel}<Icon name="down" size={16} /></Button>}>
          {(close) => <ModelList current={model?.key} onPick={(m) => { close(); void saveSetting({ model: m.key }) }} />}
        </Popover>
      </Row>
      <Row name={t.effort} about={t.effortAbout} tour="effort">
        <Pick label={t.effort} value={settings.effort ?? 'medium'} options={SCALE.map((e) => [e, text.efforts[e][0]!])} onPick={(effort) => void saveSetting({ effort })} />
      </Row>
    </>
  )
}

/** What a model may do with chats before the person says yes. */
function Asking() {
  const { askFirst = 'create_and_delete' } = useApp((s) => s.settings)
  return (
    <Row name={t.askFirst} about={t.askFirstAbout[askFirst]} tour="asking">
      <Pick label={t.askFirst} value={askFirst} options={Object.entries(t.askFirstNames) as [AskFirst, string][]} onPick={(askFirst) => void saveSetting({ askFirst })} />
    </Row>
  )
}

function Data() {
  const [importing, setImporting] = useState(false)
  const [imported, setImported] = useState<boolean | null>(null)
  const bring = async () => {
    setImporting(true)
    setImported(null)
    const result = await attempt(shell<boolean | null>('import_export'))
    setImported(result)
    if (result) await renew()
    setImporting(false)
  }
  const [manage, setManage] = useState(false)
  type Status = { latest: string | null; checked: string | null }
  const [status, setStatus] = useState<Status>({ latest: null, checked: null })
  const [saved, setSaved] = useState<number | null>(null)
  useEffect(() => {
    let active = true
    void attempt(call<Status | string[]>('copies', { status: true })).then((result) => {
      if (active && result) setStatus(Array.isArray(result) ? { latest: result.at(-1) ?? null, checked: null } : result)
    })
    return () => { active = false }
  }, [manage])
  const nice = (day: string | null) => day && new Date(`${day}T12:00`).toLocaleDateString('en', { day: 'numeric', month: 'long', year: 'numeric' })
  return (
    <>
      <Row name={text.archive.title} about={text.archive.about}><Button onClick={() => goTo('archive')}>{text.archive.open}</Button></Row>
      <Row name={t.copies} about={t.copiesAbout(nice(status.latest), nice(status.checked))}>
        {onPhone ? <OnPc>{text.phone.settings.copies}</OnPc> : <Button onClick={() => void attempt(shell('open_copies'))}>{t.openFolder}</Button>}
      </Row>
      <Row name={text.recovery.title} about={text.recovery.about} tour="backup">
        {onPhone ? <OnPc /> : <Button onClick={() => setManage(true)}>{text.recovery.open}</Button>}
      </Row>
      {manage && <Recovery close={() => setManage(false)} />}
      <Row name={t.export} about={saved === null ? t.exportAbout : t.exported(saved)}>
        <Button onClick={() => void attempt(shell<number | null>('export')).then((n) => n !== null && setSaved(n))}>{t.exportDo}</Button>
      </Row>
      {!onPhone && <Row name={t.bring} about={t.bringAbout} tour="import">
        {imported !== null && <span role="status">{imported ? t.imported : t.repeated}</span>}
        <Button disabled={importing} onClick={() => void bring()}>{importing ? t.importing : t.chooseZip}</Button>
      </Row>}
    </>
  )
}

/** How it looks. A phone keeps its own, and has its own words for some of it. */
export function Look() {
  const { theme = 'windows', size = 'medium', animate = true, expandWork = true, showVersions = true } = useApp((s) => s.settings)
  const own = text.phone.settings
  const options = <T extends string>(names: Record<T, string>) => Object.entries(names) as [T, string][]
  return (
    <>
      <Row name={t.theme} about={onPhone ? own.themeAbout : t.themeAbout}><Pick label={t.theme} value={theme} options={options(onPhone ? own.themes : t.themes)} onPick={(theme) => void saveSetting({ theme })} /></Row>
      <Row name={t.size} about={t.sizeAbout}><Pick label={t.size} value={size} options={options(t.sizes)} onPick={(size) => void saveSetting({ size })} /></Row>
      <Row name={t.animate} about={t.animateAbout}><Switch label={t.animate} on={animate} onChange={(animate) => void saveSetting({ animate })} /></Row>
      <Row name={t.showWork} about={onPhone ? own.showWorkAbout : t.showWorkAbout}>
        <Switch label={t.showWork} on={expandWork} onChange={(expandWork) => void saveSetting({ expandWork })} />
      </Row>
      <Row name={t.showVersions} about={t.showVersionsAbout} tour="versions">
        <Switch label={t.showVersions} on={showVersions} onChange={(showVersions) => void saveSetting({ showVersions })} />
      </Row>
    </>
  )
}

export function SettingsPage() {
  return (
    <div className="settings">
      <h1>{t.title}</h1>
      {onPhone
        ? <Section part="look" name={text.phone.settings.title} about={text.phone.settings.about}><ThisPhone /><Look /></Section>
        : <Section part="look" name={t.look} about={t.lookAbout}><Look /></Section>}
      <Section part="models" name={t.models} about={t.modelsAbout}><Sources /><LocalMemorySize /><NewChats /></Section>
      <Section part="instructions" name={t.instructions} about={t.instructionsAbout}><Instructions /></Section>
      <Section part="web" name={text.web.title} about={text.web.about}><WebSettings /></Section>
      <Section part="memory" name={text.memory.title} about={text.memory.about}><MemorySettings /></Section>
      <Section part="asking" name={t.asking} about={t.askingAbout}><Asking /></Section>
      <Section part="programs" name={text.agent.programs.title} about={text.agent.programs.about}><ProgramSettings /></Section>
      <Section part="connectors" name={text.github.connectors} about={text.github.connectorsAbout}><GitHubSettings /></Section>
      {!onPhone && <Section part="phones" name={text.phone.onPc.title} about={text.phone.onPc.about}><PhoneSettings /></Section>}
      <Section part="data" name={t.data} about={onPhone ? text.phone.settings.dataAbout : t.dataAbout}><Data /></Section>
      <Section part="about" name={t.about}><Updates /><News /></Section>
    </div>
  )
}

const News = () => <Row name={text.tour.title} about={text.tour.about} tour="tour"><Button onClick={() => takeTour()}>{text.tour.take}</Button></Row>
