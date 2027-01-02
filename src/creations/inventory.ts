// A model asking for the same catalog twice need not make the screen parse all
// its answers twice. Only a revision confirmed by the core may be reused.
interface Revised { revision: string }
interface Flight<T> { listeners: Set<() => boolean>; result: Promise<T | undefined> }

export class Inventory<T extends Revised> {
  private entries = new Map<string, { value: T; size: number }>()
  private flights = new Map<string, Flight<T>>()
  private used = 0

  constructor(private limit = 2, private sizeOf: (value: T) => number = () => 0, private room = 8 * 1024 * 1024) {}

  async get(scope: string, current: () => boolean, revision: () => Promise<string>, read: (current: () => boolean) => Promise<T | undefined>) {
    while (current()) {
      const wanted = await revision()
      if (!current()) return
      const cached = this.entries.get(scope)
      if (cached?.value.revision === wanted) {
        this.entries.delete(scope)
        this.entries.set(scope, cached)
        return cached.value
      }
      const key = JSON.stringify([scope, wanted])
      let flight = this.flights.get(key)
      if (!flight || ![...flight.listeners].some(here => here())) {
        const listeners = new Set([current])
        const made: Flight<T> = { listeners, result: Promise.resolve().then(() => read(() => [...listeners].some(here => here()))) }
        this.flights.set(key, flight = made)
        const done = () => { if (this.flights.get(key) === made) this.flights.delete(key) }
        void made.result.then(done, done)
      } else flight.listeners.add(current)
      let value: T | undefined
      try {
        value = await flight.result
      } finally {
        flight.listeners.delete(current)
      }
      if (!current()) return
      // A file read, last page or parallel edit may have changed the list.
      // Do not hand a half-old list to the model, even if it is complete.
      if (!value || value.revision !== await revision()) continue
      if (!current()) return
      this.remember(scope, value)
      return value
    }
  }

  private remember(scope: string, value: T) {
    const old = this.entries.get(scope)
    if (old) { this.entries.delete(scope); this.used -= old.size }
    const size = this.sizeOf(value)
    if (size > this.room) return
    this.entries.set(scope, { value, size }); this.used += size
    while (this.entries.size > this.limit || this.used > this.room) {
      const first = this.entries.keys().next().value!
      this.used -= this.entries.get(first)!.size
      this.entries.delete(first)
    }
  }
}

// A fresh catalog revision need not mean every chat changed. Reuse parsing only
// for byte-for-byte identical inputs (including links, versions and step offsets),
// keeping the cache bounded and always taking the current catalog's membership.
export class Parsed<T> {
  private entries = new Map<string, { words: string; value: T; size: number }>()
  private used = 0

  constructor(private limit = 4 * 1024 * 1024, private sizeOf: (value: T) => number = () => 0) {}

  get(key: string, input: unknown, make: () => T): T {
    const words = JSON.stringify(input)
    const old = this.entries.get(key)
    if (old) {
      this.entries.delete(key)
      this.used -= old.size
    }
    const value = old?.words === words ? old.value : make()
    const size = old?.words === words ? old.size : words.length + this.sizeOf(value)
    if (size <= this.limit) {
      this.entries.set(key, { words, value, size }); this.used += size
      while (this.used > this.limit || this.entries.size > 64) {
        const first = this.entries.keys().next().value!
        this.used -= this.entries.get(first)!.size
        this.entries.delete(first)
      }
    }
    return value
  }
}
