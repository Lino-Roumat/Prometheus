// Every word a game shows by itself. A game in another language gives its own under the same names, as `words`.

export const words = {
  start: 'Start',
  again: 'Play again',
  won: 'You did it!',
  lost: 'Game over',
  level: 'Level',
  score: 'Score',
  best: 'Best',
  lives: 'Lives',
  steps: 'Steps',
  undo: 'Undo',
  restart: 'Restart',
  jump: 'Jump',
  sound: 'Sound',
  closed: 'The door is closed.',
  needsKey: 'The door is closed. Find the key.',
  needsCoins: 'The door is closed. Take every coin.',
  needsBoxes: 'The door is closed. Push every box to its place.',
  how: {
    jump: 'Arrow keys to walk, Space to jump',
    above: 'Arrow keys to walk',
    puzzle: 'Arrow keys to walk and push. Z takes a step back, R starts over.',
  },
  tune: 'Show the sliders',
  tuned: 'Hide the sliders',
  asBefore: 'As before',
  copy: 'Copy for the chat',
  copied: 'Copied. Paste it into the chat.',
  /** What the person pastes, for the model. */
  set: 'Set these numbers in the game:',
}
export type Words = typeof words
