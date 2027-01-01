import { useState } from 'react'
import { PlayPreview } from '../play/PlayPreview'
import { titleOf } from '../panel/Card'
import { openMade, type Creation } from './state'

export function useOpenMade() {
  const [preview, setPreview] = useState<Creation | null>(null)
  const open = (c: Creation, project?: string) => c.play ? setPreview(c) : openMade(c, project)
  const dialog = preview?.play && <PlayPreview id={preview.play} name={titleOf(preview.item)} onClose={() => setPreview(null)} />
  return { open, dialog }
}
