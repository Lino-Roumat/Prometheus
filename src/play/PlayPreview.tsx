import { useEffect, useRef, useState } from 'react'
import { asProblem, call, shell } from '../host'
import { explain, text } from '../text'
import { Dialog, IconButton } from '../ui/parts'
import { onPhone } from '../phone/on'
import { phonePage } from './phonePage'
import './play.css'

const t = text.play

export function PlayPreview({ id, name, onClose }: { id: string; name: string; onClose: () => void }) {
  const frame = useRef<HTMLIFrameElement>(null)
  const [address, setAddress] = useState<string | null>(null)
  const [error, setError] = useState('')
  const [trouble, setTrouble] = useState('')
  const [blocked, setBlocked] = useState(false)
  const [needsTouch, setNeedsTouch] = useState(false)
  const [missingFiles, setMissingFiles] = useState(false)
  useEffect(() => {
    if (onPhone && !('trustedTypes' in window)) {
      setError(text.phone.cannotSeal)
      return
    }
    let here = true
    const load = async () => {
      try {
        const html = await call<string>('phone_app', { id })
        if (!here) return
        const { page, needsTouch, missingFiles } = phonePage(html, onPhone)
        const url = await shell<string>('preview', { page })
        if (here) {
          setAddress(url)
          setNeedsTouch(needsTouch)
          setMissingFiles(missingFiles)
        }
      } catch (e) {
        if (here) setError(explain(asProblem(e)).text)
      }
    }
    void load()
    const hear = (e: MessageEvent) => {
      if (!frame.current || e.source !== frame.current.contentWindow) return
      const said = e.data?.creation
      if (typeof said?.trouble === 'string') setTrouble(t => t || said.trouble.slice(0, 400))
      if (typeof said?.blocked === 'string') setBlocked(true)
    }
    window.addEventListener('message', hear)
    return () => { here = false; window.removeEventListener('message', hear) }
  }, [id])
  return <Dialog title={name} onClose={onClose} className={onPhone ? 'phone-whole phone-play' : 'desktop-play phone-play'}>
    <header className="topbar"><h2 className="bar-title">{name}</h2><IconButton icon="close" label={t.close} onClick={onClose} /></header>
    <p className="mobile-play-note">{t.mobileSession}</p>
    {error ? <p className="mobile-play-note" role="alert">{error}</p> : !address ? <p className="mobile-play-note" role="status">{t.starting}</p> :
      <iframe ref={frame} title={name} src={address} sandbox="allow-scripts allow-forms" referrerPolicy="no-referrer" allow="" />}
    {trouble && <p className="mobile-play-note" role="alert">{t.trouble} {trouble}</p>}
    {blocked && <p className="mobile-play-note" role="status">{text.panel.wantsInternet}</p>}
    {missingFiles && <p className="mobile-play-note">{t.mobileMissing}</p>}
    {needsTouch && <p className="mobile-play-note">{t.mobileUnsupported}</p>}
  </Dialog>
}
