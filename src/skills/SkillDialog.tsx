import { useEffect, useState } from 'react'
import { call } from '../host'
import { attempt } from '../store'
import { text } from '../text'
import { Icon } from '../ui/Icon'
import { Button, Dialog, IconButton, Switch } from '../ui/parts'
import { Alarms, Contents, Labels } from './Reading'
import { change, iconOf, open, use, useSkill } from './state'
import type { Origin, Whole } from './types'

const t = text.skills

export const placeOf = (o: Origin): string => (o.is === 'github' ? t.one.from.github(o.repo) : o.is === 'file' ? t.one.from.file(o.name) : t.one.from[o.is])

/** One of the person's skills: what it says, and when it may be used. */
export function SkillDialog({ id, onClose }: { id: string; onClose: () => void }) {
  const s = useSkill(id)
  const [whole, setWhole] = useState<Whole | null>(null)
  useEffect(() => {
    void attempt(call<Whole>('skill', { id })).then((w) => (w ? setWhole(w) : onClose()))
  }, [id])
  if (!s) return null
  const own = s.origin.is === 'own'
  return (
    <Dialog title={`/${s.name}`} className="skill-dialog" onClose={onClose}>
      <header className="skill-head">
        <span className="tile plain"><Icon name={iconOf(s)} /></span>
        <div><h2>/{s.name}</h2><p className="muted">{own || !s.maker ? placeOf(s.origin) : `${t.one.by(s.maker)} · ${placeOf(s.origin)}`}</p></div>
        <IconButton icon="close" label={text.close} onClick={onClose} />
      </header>
      {s.about && <p>{s.about}</p>}
      <Labels needs={s.needs} notes={whole?.notes ?? []} tokens={s.tokens} shortTokens={s.shortTokens} />
      <div className="skill-rules">
        <div><span>{t.one.alone}<small>{t.one.aloneAbout}</small></span><Switch label={t.one.alone} on={s.alone} onChange={(alone) => void change(id, { alone })} /></div>
        {own && <div><span>{t.one.stays}<small>{t.one.staysAbout}</small></span><Switch label={t.one.stays} on={s.stays} onChange={(stays) => void change(id, { stays })} /></div>}
      </div>
      {whole && <><Alarms all={whole.alarms} /><Contents inside={whole} /></>}
      <div className="actions">
        {own && <Button onClick={() => open({ is: 'form', id })}>{t.menu.change}</Button>}
        <Button kind="main" disabled={!s.on} onClick={() => use(s.name)}>{t.menu.use}</Button>
      </div>
    </Dialog>
  )
}
