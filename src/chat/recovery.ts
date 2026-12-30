import { call } from '../host'
import type { FileInfo, Settings } from '../types'
import { Checkpoints } from './checkpoints'
import { putBack, setCheckpoints } from './drafts'
import { restoreSetup } from './setupDraft'

/** Only the desktop starts this writer. A phone restores its own session in store.ts. */
export async function recover(settings: Settings, failed: () => void) {
  const { words, files, back } = await call<{ words: Record<string, string>; files: Record<string, FileInfo[]>; back: Settings['back'] }>('recover_drafts', { desktop: true })
  settings.back = back
  await restoreSetup(words.new)
  putBack(words, files)
  const writer = new Checkpoints(batch => call('save_drafts', batch), failed)
  setCheckpoints(writer)
  window.addEventListener('pagehide', () => void writer.flush())
  document.addEventListener('visibilitychange', () => {
    if (document.hidden) void writer.flush()
  })
}
