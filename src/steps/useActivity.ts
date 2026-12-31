import { useMemo, useState } from 'react'
import { useApp } from '../store'
import type { Message } from '../types'
import { thoughtStart } from '../words'
import { historyOf } from './history'

/** A live thought uses the same history disclosure as the previous tool. The first
 * thought has no history to disclose; opening its text is a separate choice. */
export function useActivity(m: Message, live: boolean, last: boolean, busy: boolean, asked: boolean, thinkingStatus: boolean, continued = false) {
  const expand = useApp(s => s.settings.expandWork ?? true)
  const [choice, setChoice] = useState<boolean>()
  const [all, setAll] = useState(false)
  const [editingId, setEditingId] = useState<string>()
  const editing = editingId === m.id
  const setEditing = (next: boolean) => setEditingId(next ? m.id : undefined)
  const [direct, setDirect] = useState<number | null>(null)
  // Untimed (older) answers still have step boundaries: never show the entire
  // accumulated reasoning as though it belonged to the latest thought.
  const at = Math.max(m.thoughtTimes?.at(-1)?.[0] ?? 0, m.steps.at(-1)?.thinkingAt ?? 0)
  const from = live && m.thinking.length > at && (m.thoughtTimes || thinkingStatus) ? at : null
  const since = useMemo(() => from === null ? 0 : thoughtStart(m.id) ?? Date.now(), [m.id, from])
  // Do not discard text in the plan editor if the answer finishes mid-edit.
  const workOpen = choice ?? ((last && editing) || (live && (expand || all)))
  const needed = from !== null || workOpen
  const history = useMemo(() => needed ? historyOf(m, last, busy, asked, from) : null, [needed, m, last, busy, asked, from])
  const first = from !== null && !continued && history?.count === 0
  const open = first ? direct === from : from !== null ? all && choice !== false : workOpen
  const toggle = () => {
    if (open) setEditing(false)
    if (first) setDirect(open ? null : from)
    else if (from !== null) {
      setAll(!open)
      if (!open && choice === false) setChoice(undefined)
    } else setChoice(!open)
  }
  // A folded thought hides the history, not a simultaneous tool or Max pass.
  const show = open || (from !== null && workOpen && !!history?.running.length)
  return { from, since, history, open, show, toggle, all, edit: { editing, setEditing }, toggleHistory: () => setAll(!all) }
}
