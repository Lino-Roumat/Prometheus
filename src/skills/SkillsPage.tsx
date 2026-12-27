import { useEffect, useState } from 'react'
import { call, shell } from '../host'
import { attempt, useApp } from '../store'
import { text } from '../text'
import { Icon, type IconName } from '../ui/Icon'
import { Nano } from '../ui/Nano'
import { Ask, Button, FindBox, IconButton, Switch } from '../ui/parts'
import { usePopup } from '../ui/Popup'
import { FormDialog } from './Form'
import { GetSkills } from './GetSkills'
import { NewerDialog } from './Newer'
import { SkillDialog } from './SkillDialog'
import { change, iconOf, makerOf, matching, open, remove, use, useShown } from './state'
import type { Skill, Whole } from './types'
import './skills.css'

const t = text.skills

/** As the one file that other AI apps open, too. */
async function save(s: Skill) {
  const whole = await attempt(call<Whole>('skill', { id: s.id }))
  if (whole) await attempt(shell('save_text', { name: `${s.name}.md`, text: whole.file }))
}

function Cell({ s, onRemove }: { s: Skill; onRemove: () => void }) {
  const menu = usePopup()
  const item = (words: string, icon: IconName, act: () => void, danger = '') => <button type="button" className={`item ${danger}`} onClick={act}><Icon name={icon} size={16} />{words}</button>
  return (
    <li data-off={!s.on} onContextMenu={menu.open}>
      <button type="button" className="creation" aria-label={`/${s.name}`} onClick={() => open({ is: 'one', id: s.id })}>
        <span className="tile plain"><Icon name={iconOf(s)} /></span>
        <b>/{s.name}</b>
        <span className="muted">{s.about}</span>
        <small><span>{makerOf(s)}</span><span>{t.needsShort[s.needs]}</span></small>
      </button>
      <Switch label={t.on(s.name)} on={s.on} onChange={(on) => void change(s.id, { on })} />
      <IconButton icon="more" size={18} label={t.more(s.name)} aria-expanded={menu.shown} onClick={menu.open} />
      {menu.shown && menu.render(<>
        {s.on && item(t.menu.use, 'speech', () => use(s.name))}
        {item(t.menu.read, 'read', () => open({ is: 'one', id: s.id }))}
        {s.origin.is === 'own' && item(t.menu.change, 'pen', () => open({ is: 'form', id: s.id }))}
        {(s.origin.is === 'github' || s.origin.is === 'ready') && item(t.menu.newer, 'redo', () => open({ is: 'newer', id: s.id }))}
        {!s.files.length && item(t.menu.file, 'save', () => void save(s))}
        {item(t.menu.remove, 'bin', onRemove, 'danger')}
      </>, `/${s.name}`)}
    </li>
  )
}

export function SkillsPage() {
  const all = useApp((s) => s.skills)
  const shown = useShown()
  const [words, setWords] = useState('')
  const [going, setGoing] = useState<Skill | null>(null)
  // the next time the page is opened it is itself again
  useEffect(() => () => open(null), [])
  // what the person got or made comes first. The order stays while they are used, or a cell would move under the mouse.
  const [given, others] = [true, false].map((ready) => all.filter((s) => (s.origin.is === 'ready') === ready)) as [Skill[], Skill[]]
  const found = words.trim() ? matching(all, words) : [...others.sort((a, b) => b.createdAt - a.createdAt), ...given.sort((a, b) => a.createdAt - b.createdAt)]
  const close = () => open(null)
  return <>
    <div className="projects creations skills">
      <header>
        <h1>{t.title}</h1>
        {all.length > 0 && <FindBox label={t.find} value={words} onChange={setWords} />}
        <div className="skill-ways">
          <Button onClick={() => open({ is: 'form' })}><Icon name="plus" />{t.make}</Button>
          <Button kind="main" data-tour="skills" onClick={() => open({ is: 'get' })}><Icon name="save" />{t.get}</Button>
        </div>
      </header>
      <ul>{found.map((s) => <Cell key={s.id} s={s} onRemove={() => setGoing(s)} />)}</ul>
      {!all.length && <div className="creations-empty"><Nano mood="read" size={78} place="local" /><h2>{t.empty}</h2><p className="muted">{t.emptyAbout}</p></div>}
      {all.length > 0 && !found.length && <p className="muted none">{t.none}</p>}
    </div>
    {going && <Ask title={t.removeAsk(going.name)} about={going.origin.is === 'own' ? t.removeOwn : t.removeAgain} yes={t.menu.remove} onYes={() => void remove(going.id)} onClose={() => setGoing(null)} />}
    {shown?.is === 'get' && <GetSkills onClose={close} />}
    {shown?.is === 'one' && <SkillDialog key={shown.id} id={shown.id} onClose={close} />}
    {shown?.is === 'form' && <FormDialog id={shown.id} onClose={close} />}
    {shown?.is === 'newer' && <NewerDialog id={shown.id} onClose={close} />}
  </>
}
