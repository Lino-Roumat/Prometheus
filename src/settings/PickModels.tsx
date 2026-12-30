import { useEffect, useState } from 'react'
import { asProblem, call } from '../host'
import { attempt, lookForModels } from '../store'
import { explain, text } from '../text'
import type { Model, Problem, Source } from '../types'
import { Icon } from '../ui/Icon'
import { Ask, Button, Dialog, FindBox, Switch } from '../ui/parts'

const t = text.pick

/** Online services have hundreds of models, so the person chooses which ones to see. */
export function PickModels({ source, onKey, onClose }: { source: Source; onKey: () => void; onClose: () => void }) {
  const [all, setAll] = useState<Model[] | null>(null)
  const [problem, setProblem] = useState<Problem | null>(null)
  const [words, setWords] = useState('')
  const [free, setFree] = useState(source.kind === 'openrouter')
  const [asking, setAsking] = useState(false)
  useEffect(() => {
    const show = (offered: Model[]) => {
      setAll(offered)
      // the core has looked again at what the chosen ones can do
      void lookForModels()
    }
    call<Model[]>('offered', { id: source.id }).then(show, (e) => setProblem(asProblem(e)))
  }, [source.id])

  const chosen = new Set(source.models.map((m) => m.id))
  const toggle = async (m: Model, on = !chosen.has(m.id)) => {
    await attempt(call('choose_model', { id: source.id, model: m, on }))
    await lookForModels()
  }
  const wanted = words.toLowerCase().split(' ').filter(Boolean)
  const shown = all?.filter((m) => (!free || m.free || chosen.has(m.id)) && wanted.every((w) => `${m.name} ${m.id}`.toLowerCase().includes(w)))
  const someFree = all?.some((m) => m.free)

  if (asking) {
    const go = async () => {
      await attempt(call('disconnect', { id: source.id }))
      await lookForModels()
      onClose()
    }
    return <Ask title={t.disconnectAsk(source.name)} about={t.disconnectAbout} yes={t.disconnect} onYes={() => void go()} onClose={() => setAsking(false)} />
  }
  return (
    <Dialog title={t.title(source.name)} onClose={onClose}>
      <h2>{t.title(source.name)}</h2>
      <p className="muted">{t.about}</p>
      <FindBox label={t.find} value={words} onChange={setWords} />
      {(someFree || free) && <div className="free"><span>{t.freeOnly}</span><Switch label={t.freeOnly} on={free} onChange={setFree} /></div>}
      {shown && shown.length > 200 && <small>{t.more}</small>}
      <div className="pick-list">
        {problem && <p>{explain(problem).text}</p>}
        {!all && !problem && <p className="muted">{text.models.looking}</p>}
        {shown?.length === 0 && <p className="muted">{t.none}</p>}
        {shown?.slice(0, 200).map((m) => (
          <div key={m.id} className="offered-model">
          <button type="button" role="checkbox" aria-checked={chosen.has(m.id)} className="item" onClick={() => void toggle(m)}>
            <i className="tick">{chosen.has(m.id) && <Icon name="check" size={14} />}</i>
            <span className="name">{m.name}<small>{m.id}</small></span>
            {m.free && <small>{t.free}</small>}
          </button>
          {chosen.has(m.id) && <select aria-label={t.pictures(m.name)}
            value={String(source.models.find(x => x.id === m.id)?.visionOverride ?? 'auto')}
            onChange={e => void toggle({ ...m, visionOverride: e.target.value === 'auto' ? null : e.target.value === 'true' }, true)}>
            <option value="auto">{t.auto}</option>
            <option value="true">{t.yes}</option>
            <option value="false">{t.no}</option>
          </select>}
          </div>
        ))}
      </div>
      <div className="actions">
        <Button kind="danger" onClick={() => setAsking(true)}>{t.disconnect}</Button>
        <Button onClick={onKey}>{t.key}</Button>
        <span className="space" />
        <Button kind="main" onClick={onClose}>{t.done}</Button>
      </div>
    </Dialog>
  )
}
