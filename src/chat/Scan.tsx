import { useState } from 'react'
import { text } from '../text'
import { scan } from '../text/scan'
import type { FileInfo, Model } from '../types'
import { Button, Dialog } from '../ui/parts'
import { addFile } from './files'

export function destination(model: Model | null) {
  return !model?.vision ? scan.needs : model.place === 'cloud' ? scan.away(model.sourceName) : scan.here(model.name)
}

async function render(file: File, number: number) {
  if (!Number.isSafeInteger(number) || number < 1 || file.size > 20 * 1024 * 1024) throw Error()
  const [pdf, worker] = await Promise.all([import('pdfjs-dist'), import('pdfjs-dist/build/pdf.worker.min.mjs?url')])
  pdf.GlobalWorkerOptions.workerSrc = worker.default
  const task = pdf.getDocument({ data: await file.arrayBuffer(), stopAtErrors: true, canvasMaxAreaInBytes: 16777216 })
  try {
    const doc = await task.promise
    const page = await doc.getPage(number)
    const { width, height } = page.getViewport({ scale: 1 })
    const viewport = page.getViewport({ scale: 1568 / Math.max(width, height) })
    const canvas = document.createElement('canvas')
    canvas.width = Math.ceil(viewport.width)
    canvas.height = Math.ceil(viewport.height)
    await page.render({ canvas, viewport }).promise
    const blob = await new Promise<Blob | null>(resolve => canvas.toBlob(resolve, 'image/jpeg', 0.92))
    if (!blob) throw Error()
    return new File([blob], file.name.replace(/\.pdf$/i, '') + '.pdf-p' + number + '.jpg', { type: blob.type })
  } finally {
    await task.destroy()
  }
}

export function Scan({ file, model, close, put }: { file: File; model: Model | null; close: () => void; put: (info: FileInfo) => void }) {
  const [number, choose] = useState('1')
  const [busy, wait] = useState(false)
  const [failed, fail] = useState(false)
  async function attach() {
    wait(true)
    try {
      put(await addFile(await render(file, Number(number)), false))
      fail(false)
      choose('1')
      close()
    } catch {
      fail(true)
    } finally {
      wait(false)
    }
  }
  return <Dialog title={file.name} locked={busy} onClose={close}>
    <h2>{file.name}</h2>
    <p>{scan.saved}</p>
    <p>{destination(model)}</p>
    <label>{scan.number} <input type="number" min="1" disabled={busy} value={number} onChange={e => choose(e.target.value)} /></label>
    {failed && <p role="alert">{scan.failed}</p>}
    <Button disabled={busy} onClick={close}>{text.cancel}</Button>
    <Button kind="main" disabled={busy} onClick={() => void attach()}>{scan.add}</Button>
  </Dialog>
}
