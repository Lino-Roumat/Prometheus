import { field } from '../steps/field'
import type { Kind } from '../steps/field'
import { useApp } from '../store'
import { text } from '../text'
import type { Message } from '../types'
import { Icon } from '../ui/Icon'
import './skills.css'

const t = text.skills.step
export const USE = 'use_skill'

const name = (s: Parameters<Kind['now']>[0]) => field(s, 'skill') ?? ''

/** How the step looks with which a model starts a skill, or reads more of it. */
export const skillKinds: Record<string, Kind> = {
  [USE]: {
    mood: 'read',
    icon: 'cap',
    now: (s) => t.now(name(s)),
    line: (s) => (s.state === 'failed' ? t.failed : field(s, 'file') ? t.file(field(s, 'file')!, name(s)) : t.used(name(s))),
  },
}

/** Which skills made an answer what it is, and the way to have it without one. */
export function Used({ m, live, busy, onWithout }: { m: Message; live: boolean; busy: boolean; onWithout: (name: string) => void }) {
  const asked = useApp((s) => s.open?.messages.find((q) => q.id === m.parentId)?.skill?.name)
  const started = m.steps.filter((s) => s.tool === USE && s.state === 'done').map(name)
  const names = [...new Set([asked, ...started])].filter((n): n is string => !!n && !m.without.includes(n))
  return (
    <>
      {names.map((n) => (
        <div key={n} className="step used-skill">
          <Icon name="cap" /><span>{t.used(n)}</span>
          {!live && <button type="button" className="quiet" disabled={busy} onClick={() => onWithout(n)}>{t.without}</button>}
        </div>
      ))}
      {m.without.length > 0 && <div className="step used-skill"><Icon name="cap" /><span>{t.done(m.without)}</span></div>}
    </>
  )
}
