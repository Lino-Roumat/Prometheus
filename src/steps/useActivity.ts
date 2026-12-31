import { useMemo, useState } from 'react'
import { useApp } from '../store'
import type { Message } from '../types'
import { thoughtStart } from '../words'
import { historyOf } from './history'

/** One disclosure for work in every status. The preference only shows the
 * current tool; it does not mark the history as open. */
export function useActivity(m: Message, live: boolean, last: boolean, busy: boolean, asked: boolean, thinkingStatus: boolean, continued = false) {
  const expand = useApp(s => s.settings.expandWork ?? true)
  const [liveOpen, setLiveOpen] = useState(false)
  const [finishedId, setFinishedId] = useState<string>()
  const [editingId, setEditingId] = useState<string>()
  const editing = editingId === m.id
  const setEditing = (next: boolean) => setEditingId(next ? m.id : undefined)
  const [direct, setDirect] = useState<{ id: string; from: number } | null>(null)
  // Untimed (older) answers still have step boundaries: never show the entire
  // accumulated reasoning as though it belonged to the latest thought.
  const at = Math.max(m.thoughtTimes?.at(-1)?.[0] ?? 0, m.steps.at(-1)?.thinkingAt ?? 0)
  const from = live && m.thinking.length > at && (m.thoughtTimes || thinkingStatus) ? at : null
  const since = useMemo(() => from === null ? 0 : thoughtStart(m.id) ?? Date.now(), [m.id, from])
  // Live history follows this visible answer through its statuses, but folds at
  // completion. Never discard an unfinished plan edit merely because it finished.
  const workOpen = (live ? liveOpen : finishedId === m.id) || (last && editing)
  const needed = from !== null || workOpen || (live && expand)
  const history = useMemo(() => needed ? historyOf(m, last, busy, asked, from) : null, [needed, m, last, busy, asked, from])
  const first = from !== null && !continued && history?.count === 0
  const open = first ? direct?.id === m.id && direct.from === from : workOpen
  const toggle = () => {
    if (open) setEditing(false)
    if (first) setDirect(open ? null : { id: m.id, from })
    else if (live) setLiveOpen(!open)
    else setFinishedId(open ? undefined : m.id)
  }
  // Even with a folded timeline, a simultaneous tool or Max pass remains
  // visible when current-work display is enabled.
  const show = open || (live && expand && !!history?.running.length)
  return { from, since, history, open, show, toggle, edit: { editing, setEditing } }
}
