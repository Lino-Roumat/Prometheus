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

  tries: {
    page: ['It tries out what it made', 'Before your agent says that a page or a game is done, it opens it out of sight, presses its buttons and keys, and repairs what breaks.'],
    list: ['See how far a big job is', 'For larger work in a project’s folder, the model writes down its steps and ticks them off. You see what is done and what comes next.'],
    quick: ['A quicker start', 'In a project’s folder, a model reads about 40% less before its first word. Tools for other things, such as quizzes, come when you ask for them.'],
    /** What the pictures show. */
    ask: 'Give me a quiz about this project.',
    trouble: 'score is not defined (js/game.js, line 12)',
    steps: ['Draw the board', 'Move the snake with the arrow keys', 'Count the apples', 'End the game at the walls'],
  },

  search: ['Find the right message', 'Search takes you to the matching message. If it’s in another version, read it first and choose whether to continue there. Press Enter to open your latest search.'],

  checks: ['Clearer page checks', 'An error keeps Play on hold until the page passes a new check. Open the steps to see what the agent skipped or couldn’t check offline.'],
} as const
