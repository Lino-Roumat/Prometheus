import { useEffect, useRef, useState, type KeyboardEvent, type ReactNode } from 'react'
import { useApp } from '../store'
import { text } from '../text'
import { Icon } from '../ui/Icon'
import { iconOf, makerOf, matching, missing, openSkills } from './state'
import './skills.css'

const t = text.skills

interface In {
  words: string
  /** Where the person is in them. */
  at: number
  /** The project of the chat has a folder. */
  folder: boolean
  /** They answer a question, so nothing here is a command. */
  off: boolean
  onWords: (words: string) => void
}

/** The list over the message box while a command is typed. `onKey` says whether a key was for the list. */
export function useCommands({ words, at, folder, off, onWords }: In): { list: ReactNode; onKey: (e: KeyboardEvent) => boolean } {
  const skills = useApp((s) => s.skills)
  const programs = useApp((s) => s.programs)
  const [marked, setMarked] = useState(0)
  /** What was typed when the person closed the list. */
  const [closed, setClosed] = useState<string | null>(null)
  const typed = /^\/\S*/.exec(words)?.[0] ?? null
  const here = !off && typed !== null && at > 0 && at <= typed.length && closed !== typed
  const rows = here ? matching(skills.filter((s) => s.on && `/${s.name}`.includes(typed.slice(1).toLowerCase())), typed) : []
  const box = useRef<HTMLDivElement>(null)
  useEffect(() => { setMarked(0); setClosed((c) => (c === typed ? c : null)) }, [typed])
  useEffect(() => { box.current?.querySelector('[aria-selected="true"]')?.scrollIntoView({ block: 'nearest' }) }, [marked])
  if (!here || (!rows.length && typed !== '/')) return { list: null, onKey: () => false }

  const pick = (n: number) => {
    const s = rows[n]
    if (!s) return openSkills({ is: 'get' })
    onWords(`/${s.name} ${words.slice(typed.length).trimStart()}`)
  }
  const onKey = (e: KeyboardEvent) => {
    if (e.nativeEvent.isComposing) return false
    // a command that is complete is sent as it is
    const whole = rows.some((s) => `/${s.name}` === typed)
    if (e.key === 'Escape') setClosed(typed)
    else if (e.key === 'ArrowDown') setMarked((marked + 1) % (rows.length + 1))
    else if (e.key === 'ArrowUp') setMarked((marked + rows.length) % (rows.length + 1))
    else if (e.key === 'Tab' && !e.shiftKey && rows.length) pick(marked)
    else if (e.key === 'Enter' && !e.shiftKey && !(whole && marked === 0)) pick(marked)
    else return false
    e.preventDefault()
    return true
  }
  const list = (
    // the message box keeps the keyboard
    <div ref={box} className="menu commands" role="listbox" aria-label={t.box.label} onMouseDown={(e) => e.preventDefault()}>
      <div>
        {rows.map((s, n) => (
          <button key={s.id} type="button" tabIndex={-1} role="option" aria-selected={n === marked} aria-label={`/${s.name}`} className="item" onMouseMove={() => setMarked(n)} onClick={() => pick(n)}>
            <i><Icon name={iconOf(s)} /></i>
            <span><b>/{s.name}</b><small>{s.about}</small></span>
            <small>{missing(s.needs, folder, !!programs) ? t.needsShort[s.needs] : makerOf(s)}</small>
          </button>
        ))}
      </div>
      <button type="button" tabIndex={-1} role="option" aria-selected={marked === rows.length} className="item" onMouseMove={() => setMarked(rows.length)} onClick={() => pick(rows.length)}>
        <i><Icon name="plus" /></i><span>{t.box.more}</span>
      </button>
    </div>
  )
  return { list, onKey }
}
