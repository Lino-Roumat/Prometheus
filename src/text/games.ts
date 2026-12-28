// The words for the steps of a model that makes a game: see src/games.

const KINDS: Record<string, string> = { jump: 'jump and run', explore: 'explorer game', puzzle: 'puzzle', space: 'space shooter' }
const kind = (name: string) => KINDS[name] ?? 'game'

export const games = {
  starting: (name: string) => `Getting a ${kind(name)} ready`,
  started: (name: string) => `Began with a ${kind(name)} that already works`,
  notStarted: 'Could not begin a game',
  playing: 'Playing the game',
  played: 'Played the game, and nothing broke',
  playedTimes: (n: number) => `Played the game ${n} times`,
  broke: 'Played the game and found a problem',
  notOpened: 'Could not open the game to play it',
  itReturned: 'It found:',
}
