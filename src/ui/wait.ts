let beats: Worker | null = null
const waiting = new Map<number, () => void>()
let last = 0

/** Waits so many milliseconds, also while the window is not in view. There a browser only looks at the time once a second, and after some minutes once a minute, but not in a worker. */
export function wait(ms: number): Promise<void> {
  if (!document.hidden) return new Promise((go) => setTimeout(go, ms))
  if (!beats) {
    beats = new Worker(URL.createObjectURL(new Blob(['onmessage = (e) => setTimeout(() => postMessage(e.data[0]), e.data[1])'])))
    beats.onmessage = (e: MessageEvent<number>) => {
      waiting.get(e.data)?.()
      waiting.delete(e.data)
    }
  }
  const id = ++last
  return new Promise((go) => {
    waiting.set(id, go)
    beats!.postMessage([id, ms])
  })
}
