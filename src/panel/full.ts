import { useEffect, useRef, useState } from 'react'
import { useBack } from '../phone/back'

/** Keep the same frame and its state when filling the window, even from the wide library view. */
export function useFull() {
  const box = useRef<HTMLDivElement>(null)
  const [full, setFull] = useState(false)
  const exit = () => setFull(false)
  useBack(full, exit)
  useEffect(() => {
    if (!full) return
    const panel = box.current?.parentElement
    const key = (e: KeyboardEvent) => {
      if (e.key === 'Escape') exit()
    }
    const hear = (e: MessageEvent) => {
      if (e.source && e.source === panel?.querySelector('iframe')?.contentWindow && e.data?.creation?.escape === true) exit()
    }
    window.addEventListener('keydown', key)
    window.addEventListener('message', hear)
    return () => {
      window.removeEventListener('keydown', key)
      window.removeEventListener('message', hear)
      panel?.querySelector<HTMLButtonElement>('.enter-full')?.focus()
    }
  }, [full])
  return { box, full, enter: () => setFull(true), exit }
}
