import { call } from '../host'
import { answered, attempt, useApp } from '../store'
import { text } from '../text'
import type { OpenChat } from '../types'
import { Icon } from '../ui/Icon'
import { Button } from '../ui/parts'

const t = text.box.readOnly

/** Over the message box after a review, for as long as nothing may be changed in this chat. The core decides that. */
export function ReadOnly({ chatId, busy, onAllowed }: { chatId?: string; busy: boolean; onAllowed: () => void }) {
  const on = useApp((s) => !!chatId && s.open?.chat.id === chatId && !!s.open.readOnly)
  if (!on) return null
  const allow = async () => {
    const open = await attempt(call<OpenChat>('allow_changes', { id: chatId }))
    if (open) answered(open)
    if (open) onAllowed()
  }
  return (
    <div className="read-only" role="note">
      <Icon name="eye" size={16} />
      <span><b>{t.name}</b> {t.about}</span>
      <Button disabled={busy} onClick={() => void allow()}>{t.allow}</Button>
    </div>
  )
}
