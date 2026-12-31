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

  built: ['A folder for each game and app', 'Ask for a game or an app in any chat. It gets a folder in Documents, Prometheus, where the model writes, plays and repairs it. “Open the folder” is in the panel.'],
  /** The game in the picture. */
  game: 'Dragon cards',
  apart: ['Other chats only when you ask', 'Nothing from your other chats is added by itself any more. Ask for it, and the model looks there. A project now remembers only decisions that last.'],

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
} as const
