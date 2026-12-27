import { useEffect, useState } from 'react'
import { Diff } from '../agent/Diff'
import { call } from '../host'
import { attempt } from '../store'
import { text } from '../text'
import { Button, Dialog } from '../ui/parts'
import { Alarms } from './Reading'
import { open, take, useSkill } from './state'
import type { Newer } from './types'

const t = text.skills.newer

/** Looks where a skill came from. Nothing is changed before the person saw what is new. */
export function NewerDialog({ id, onClose }: { id: string; onClose: () => void }) {
  const s = useSkill(id)
  /** undefined until it is known, null when there is none. */
  const [found, setFound] = useState<Newer | null>()
  const [busy, setBusy] = useState(false)
  useEffect(() => {
    let here = true
    void attempt(call<Newer | null>('newer_skill', { id }).then((n) => ({ n }))).then((r) => here && (r ? setFound(r.n) : onClose()))
    return () => void (here = false)
  }, [id])
  if (!s) return null
  const update = async () => {
    setBusy(true)
    const got = await take(found!.look, [found!.n], id)
    setBusy(false)
    if (got) open({ is: 'one', id })
  }
  return (
    <Dialog title={t.title(s.name)} className="skill-dialog" onClose={onClose}>
      <h2>{t.title(s.name)}</h2>
      {found === undefined && <p className="muted trying" role="status"><i className="busy" />{t.looking}</p>}
      {found === null && <p role="status">{t.none}</p>}
      {found && (
        <>
          <p className="muted">{t.about}</p>
          <Alarms all={found.alarms ?? []} />
          {found.change.diff && <Diff text={found.change.diff} />}
          {!!found.files?.length && <p>{t.files(found.files)}</p>}
        </>
      )}
      <div className="actions">
        {found ? <><Button onClick={onClose}>{t.keep}</Button><Button kind="main" disabled={busy} onClick={() => void update()}>{t.update}</Button></> : <Button onClick={onClose}>{text.close}</Button>}
      </div>
    </Dialog>
  )
}
