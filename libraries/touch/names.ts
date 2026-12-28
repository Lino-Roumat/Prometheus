// What a key is called, for the buttons and for the app, which reads them from the code of a game (src/games/touch.ts).

/** The keys with a name, and the numbers older games ask for. */
export const NUMBERS: Record<string, number> = { ArrowLeft: 37, ArrowUp: 38, ArrowRight: 39, ArrowDown: 40, ' ': 32, Enter: 13, Escape: 27, Shift: 16 }
const SAME: Record<string, string> = { space: ' ', spacebar: ' ', left: 'ArrowLeft', right: 'ArrowRight', up: 'ArrowUp', down: 'ArrowDown', esc: 'Escape' }
const CALLED = Object.fromEntries(Object.keys(NUMBERS).map((key) => [key.toLowerCase(), key]))

/** As a browser says it in `event.key`, whatever a game calls it. */
export const keyOf = (name: string): string =>
  SAME[name.toLowerCase()] ?? CALLED[name.toLowerCase()] ?? name.replace(/^(?:Key([A-Z])|Digit(\d))$/, (_, letter, digit) => letter?.toLowerCase() ?? digit)

/** What it is in the code of a page. An empty place between quotes says nothing to anybody. */
export const written = (key: string) => (key === ' ' ? 'Space' : key)
