import { useMemo, useState } from 'react'
import { useApp } from '../store'
import type { Message } from '../types'
import { thoughtStart } from '../words'
import { historyOf } from './history'

/** One disclosure for work in every status. The preference only shows the
 * current tool; it does not mark the history as open. */
export function useActivity(m: Message, live: boolean, last: boolean, busy: boolean, asked: boolean, thinkingStatus: boolean) {
  const expand = useApp(s => s.settings.expandWork ?? true)
  const [liveId, setLiveId] = useState<string>()
  const [finishedId, setFinishedId] = useState<string>()
  const [editingId, setEditingId] = useState<string>()
  const editing = editingId === m.id
  const setEditing = (next: boolean) => setEditingId(next ? m.id : undefined)
  // Untimed (older) answers still have step boundaries: never show the entire
  // accumulated reasoning as though it belonged to the latest thought.
  const at = Math.max(m.thoughtTimes?.at(-1)?.[0] ?? 0, m.steps.at(-1)?.thinkingAt ?? 0)
  const from = live && m.thinking.length > at && (m.thoughtTimes || thinkingStatus) ? at : null
  const since = useMemo(() => from === null ? 0 : thoughtStart(m.id) ?? Date.now(), [m.id, from])
  // Keep the explicit choice through every status of this record, including
  // its first thought. Steps decides whether to show just that thought or full
  // history. A question-card continuation is a new record in the same article,
  // so its history starts folded, as does a finished answer. Keep an unsaved edit.
  const open = (live ? liveId === m.id : finishedId === m.id) || (last && editing)
  const needed = open || (live && expand)
  const history = useMemo(() => needed ? historyOf(m, last, busy, asked, from) : null, [needed, m, last, busy, asked, from])
  const toggle = () => {
    if (open) setEditing(false)
    if (live) setLiveId(open ? undefined : m.id)
    else setFinishedId(open ? undefined : m.id)
  }
  // Even with a folded timeline, a simultaneous tool or Max pass remains
  // visible when current-work display is enabled.
  const show = open || (live && expand && !!history?.running.length)
  return { from, since, history, open, show, toggle, edit: { editing, setEditing } }
}
