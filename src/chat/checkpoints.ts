/** Only words and local file IDs cross this boundary. A fixed interval also covers continuous typing. */
type Text = { words: string; ids?: string[]; remaining?: string[]; after?: string; begin?: boolean }
type Batch = Record<string, Text>

export class Checkpoints {
  private dirty = new Map<string, Text>()
  private timer?: ReturnType<typeof setTimeout>
  private writing = Promise.resolve()
  private latest = new Map<string, Text>()
  private warned = false

  constructor(private save: (batch: Batch) => Promise<unknown>, private failed: () => void) {}

  change(id: string, value: Text) {
    this.latest.set(id, value)
    this.dirty.set(id, value)
    this.schedule(300)
  }

  private schedule(ms: number) {
    this.timer ??= setTimeout(() => void this.flush(), ms)
  }

  /** Serialize writes. On failure retry the latest text, never an older snapshot over it. */
  flush() {
    clearTimeout(this.timer)
    this.timer = undefined
    if (!this.dirty.size) return this.writing
    const batch = this.dirty
    this.dirty = new Map()
    this.writing = this.writing.then(async () => {
      try {
        await this.save(Object.fromEntries(batch))
        for (const [id, value] of batch) {
          if (this.latest.get(id) === value) this.latest.delete(id)
        }
        this.warned = false
      } catch {
        if (!this.warned) this.failed()
        this.warned = true
        for (const [id, value] of batch) {
          if (this.latest.get(id) === value) this.dirty.set(id, value)
        }
        if (this.dirty.size) this.schedule(3000)
      }
    })
    return this.writing
  }
}
