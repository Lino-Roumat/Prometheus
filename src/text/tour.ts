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

  agent: {
    read: ['Fewer repeated reads', 'When a model asks for the same file twice in one batch, Prometheus reads it once. Open the steps under an answer to see which results it reused.'],
    find: ['Pick up the search where it stopped', 'Your model can ask for the next set of matches in a big project. On long lines, it sees the part around the words it searched for.'],
    sample: 'recipe',
  },

  links: {
    shared: ['What one chat made, all can use', 'Every chat and thread of a project can now open what was made in the others, and change it. The change is there in all of them, with Undo.'],
    plus: ['Link creations and chats with +', 'The + in the message box now also links a creation or a whole conversation, from any project or from none.'],
    /** What the picture shows. */
    page: 'Harbour map',
  },
} as const
