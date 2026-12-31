// The tours that show what is new. How to write one: ARCHITECTURE.md, "The tour of a version".

export const tour = {
  title: 'What’s new',
  about: 'A short tour of the newest versions.',
  take: 'Take the tour',
  from: (version: string) => `New in version ${version}`,
  at: (n: number, of: number) => `${n} of ${of}`,
  skip: 'Skip',
  back: 'Back',
  next: 'Next',
  done: 'Done',
  notes: 'Read more',

  calm: ['A calmer chat', 'You see only what a model is doing now. Finished steps, thoughts and answered questions fold away, and a click opens them.'],
  /** The question in the picture, which was answered. */
  asked: 'What kind of game should it be?',
  said: 'A dungeon crawler',
  full: ['The whole window for your game', 'Fill the window now hides every bar around a game or app. Escape, or the small handle at the top, brings them back.'],

  whole: ['Bigger games, written whole', 'Ask a local model for a rogue-lite, a card game or an RPG, with a list of what it needs. It now writes a game of its own instead of filling in a kit for simple games.'],
  /** What the person asks for in the picture, and the game that comes of it. */
  wish: 'Make me a rogue-lite with three upgrades after each room and one boss.',
  rogue: 'Ash Halls',
  kept: ['What you make shows up', 'Games and apps now open also when a model begins the code right behind a sentence. A small change no longer lands inside a longer number or word.'],

  buttons: ['Card games are checked too', 'Prometheus now also plays games made of buttons, and has the model repair what doesn’t start. A change that a model wrote incompletely is no longer lost.'],
  /** The game in the picture, and what it said. */
  cards: 'Card battle',
  cardsError: 'log is not defined',
} as const
