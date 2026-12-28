// The keys of the player, and the buttons on a touch screen, which count as keys.

export type Way = 'left' | 'right' | 'up' | 'down'
export type Act = Way | 'jump' | 'go' | 'again' | 'undo'

const KEYS: Record<string, Act[]> = {
  arrowleft: ['left'], a: ['left'],
  arrowright: ['right'], d: ['right'],
  arrowup: ['up', 'jump'], w: ['up', 'jump'],
  arrowdown: ['down'], s: ['down'],
  ' ': ['jump', 'go'], enter: ['go'],
  r: ['again'], z: ['undo'],
}

export class Keys {
  private held = new Set<string>()
  /** Pressed since the last picture, also when they were let go again meanwhile. */
  private fresh = new Set<string>()

  constructor(private onPress: (acts: Act[]) => void) {
    addEventListener('keydown', (e) => {
      // a slider has its own use for them
      if (e.target instanceof Element && e.target.closest('input, textarea, select')) return
      if (e.ctrlKey || e.metaKey || e.altKey) return
      const key = e.key.toLowerCase()
      if (KEYS[key]) e.preventDefault()
      if (!e.repeat) this.press(key)
    })
    addEventListener('keyup', (e) => this.release(e.key.toLowerCase()))
    addEventListener('blur', () => this.forget())
  }

  press(key: string) {
    this.held.add(key)
    this.fresh.add(key)
    this.onPress(KEYS[key] ?? [])
  }
  release(key: string) {
    this.held.delete(key)
  }
  forget() {
    this.held.clear()
    this.fresh.clear()
  }
  /** After each picture. */
  seen() {
    this.fresh.clear()
  }

  private any = (keys: Set<string>, what: string) => keys.has(what.toLowerCase()) || [...keys].some((k) => KEYS[k]?.includes(what as Act))
  /** An act such as "left", or any key by its name. */
  down = (what: string) => this.any(this.held, what) || this.any(this.fresh, what)
  tapped = (what: string) => this.any(this.fresh, what)
}
