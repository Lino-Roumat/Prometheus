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

  tried: ['It checks its own work', 'Ask for a game or an app, and Prometheus writes down what must work. It tries each point, repairs what fails and shows what really works. You can change the list.'],
  /** The points in the picture, and what was measured for the one that doesn't work. */
  points: ['Cards are dealt at the start', 'The stairs lead to the next floor', 'A potion heals the hero', 'The boss is hard, but fair'],
  floor: 'Floor 1',
  ring: ['See how full the chat is', 'The ring beside the model shows how much of its memory this chat fills. When it turns red, answers may get worse, and a new chat helps.'],
  /** The model in the picture. */
  model: 'Qwen4 35B',

  built: ['A folder for each game and app', 'Ask for a game or an app in any chat. It gets a folder in Documents, Prometheus, where the model writes, plays and repairs it. “Open the folder” is in the panel.'],
  /** The game in the picture. */
  game: 'Dragon cards',
  apart: ['Other chats only when you ask', 'Nothing from your other chats is added by itself any more. Ask for it, and the model looks there. A project now remembers only decisions that last.'],

  blocks: ['Better pieces for building games', 'Ask for a dungeon crawler, card game, RPG or rogue-lite. Prometheus can use tested pieces for maps, turns, fights, cards, items, quests and saves.'],
  oldKit: ['The old game kit is retired', 'Games that used the old engine no longer run here. Your code and saves are kept. New games use the pieces they need.'],
} as const
