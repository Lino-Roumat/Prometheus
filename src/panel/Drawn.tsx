import { useEffect, useRef, useState } from 'react'
import { shell } from '../host'
import { attempt } from '../store'
import { emptyPage } from './half'
import type { Page } from './page'

/** A page that isn't finished. It is only drawn, in the same seal, and what goes wrong in it is not asked for. */
export function Drawn({ page: { marks, html }, title }: { page: Page; title: string }) {
  const frame = useRef<HTMLIFrameElement>(null)
  const [address, setAddress] = useState<string | null>(null)
  const [ready, setReady] = useState(false)
  useEffect(() => {
    let current = true
    void attempt(shell<string>('preview', { page: emptyPage(marks) })).then((a) => current && setAddress(a))
    return () => {
      current = false
      setAddress(null)
      setReady(false)
    }
  }, [marks])
  useEffect(() => {
    if (ready) frame.current?.contentWindow?.postMessage({ half: html }, '*')
  }, [ready, html])
  return (
    <div className="page">
      {address && <iframe key={address} ref={frame} onLoad={() => setReady(true)} title={title} src={address} sandbox="allow-scripts" referrerPolicy="no-referrer" allow="" />}
    </div>
  )
}
