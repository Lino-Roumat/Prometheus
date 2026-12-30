import { useState } from 'react'
import { call } from '../host'
import { attempt, get, set, useApp } from '../store'
import { text } from '../text'
import { Button } from '../ui/parts'

const t = text.settings

export function Instructions() {
  const saved = useApp((s) => s.settings.instructions) ?? ''
  const [draft, setDraft] = useState<string | undefined>(() => {
    try { return localStorage.getItem('prometheus.instructions.draft') ?? undefined } catch { return undefined }
  })
  const [saving, setSaving] = useState(false)
  const words = draft ?? saved

  // Keep the draft available for another try if the PC did not confirm the save.
  const save = async () => {
    setSaving(true)
    await attempt(call('set', { key: 'instructions', value: words }).then(() => {
      set({ settings: { ...get().settings, instructions: words } })
      setDraft(undefined)
      try { localStorage.removeItem('prometheus.instructions.draft') } catch { /* private mode */ }
    }))
    setSaving(false)
  }

  return (
    <div className="field" data-tour="instructions">
      <textarea aria-label={t.instructions} aria-describedby="instructions-note" rows={5} placeholder={t.instructionsHint}
        value={words} readOnly={saving} onChange={(e) => {
          const next = e.target.value === saved ? undefined : e.target.value
          setDraft(next)
          try { next === undefined ? localStorage.removeItem('prometheus.instructions.draft') : localStorage.setItem('prometheus.instructions.draft', next) } catch { /* private mode */ }
        }} />
      <p className="muted" id="instructions-note">{t.instructionsOnline} {t.instructionsSpeed} {t.instructionsTooLong}</p>
      <div className="free">
        <span className="muted">{t.instructionsLength(Array.from(words).length)}</span>
        <Button kind="main" disabled={saving || words === saved} onClick={() => void save()}>{text.save}</Button>
      </div>
    </div>
  )
}
