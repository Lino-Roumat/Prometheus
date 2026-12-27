import { useEffect, useState } from 'react'
import { call } from '../host'
import { attempt, useApp } from '../store'
import { text } from '../text'
import { Button, Dialog } from '../ui/parts'
import { open, use, useSkill, write, writer, type Written } from './state'
import type { Whole } from './types'

const t = text.skills.form

/** The command a name becomes, close to how the core makes it. */
export const commandOf = (name: string) => name.trim().toLowerCase().replace(/[^\p{L}\p{N}]+/gu, '-').replace(/^-+|-+$/g, '')
export const isWhole = (w: Written) => !!commandOf(w.name) && !!w.words.trim()

/** What a skill of the person's own is made of. */
export function Fields({ value, onChange, disabled }: { value: Written; onChange: (w: Written) => void; disabled?: boolean }) {
  const command = commandOf(value.name)
  return (
    <>
      <label className="field">{t.name}<input value={value.name} disabled={disabled} placeholder={t.nameHint} maxLength={60} onChange={(e) => onChange({ ...value, name: e.target.value })} />{command && <small className="muted">{t.command(command)}</small>}</label>
      <label className="field">{t.when}<input value={value.when} disabled={disabled} placeholder={t.whenHint} maxLength={1000} onChange={(e) => onChange({ ...value, when: e.target.value })} /></label>
      <label className="field">{t.how}<textarea rows={Math.min(14, Math.max(6, value.words.split('\n').length + 1))} value={value.words} disabled={disabled} placeholder={t.howHint} onChange={(e) => onChange({ ...value, words: e.target.value })} /></label>
    </>
  )
}

/** Makes a skill, or changes one the person made. */
export function FormDialog({ id, onClose }: { id?: string; onClose: () => void }) {
  const old = useSkill(id ?? '')
  const helper = useApp(writer)
  const [w, setW] = useState<Written | null>(id ? null : { name: '', when: '', words: '' })
  const [saving, setSaving] = useState(false)
  useEffect(() => {
    if (id) void attempt(call<Whole>('skill', { id })).then((all) => (all ? setW({ name: all.skill.name, when: all.skill.about, words: all.words }) : onClose()))
  }, [id])
  if (!w) return null
  const save = async () => {
    if (!isWhole(w) || saving) return
    setSaving(true)
    const s = await write(id ?? null, w)
    setSaving(false)
    if (s) open({ is: 'one', id: s.id })
  }
  const title = old ? t.change(old.name) : t.title
  return (
    <Dialog title={title} className="skill-dialog" onClose={onClose} typing>
      <form onSubmit={(e) => { e.preventDefault(); void save() }}>
        <h2>{title}</h2>
        {!old && <p className="muted">{t.about}</p>}
        <Fields value={w} onChange={setW} />
        <div className="actions">
          {!old && helper && <Button className="apart" onClick={() => use(helper.name)}>{t.write}</Button>}
          <Button onClick={onClose}>{text.cancel}</Button>
          <Button kind="main" type="submit" disabled={!isWhole(w) || saving}>{text.save}</Button>
        </div>
      </form>
    </Dialog>
  )
}
