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

  calm: ['A calmer chat', 'You see only what a model is doing now. Finished steps, thoughts and answered questions fold away, and a click opens them.'],
  /** The question in the picture, which was answered. */
  asked: 'What kind of game should it be?',
  said: 'A dungeon crawler',
  full: ['The whole window for your game', 'Fill the window now hides every bar around a game or app. Escape, or the small handle at the top, brings them back.'],
} as const
