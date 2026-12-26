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

  fixes: {
    doing: ['See what it is really doing', 'Nano now shows the work itself: coding, reading, drawing, searching or saving to memory. Every step under an answer has its own picture too.'],
    remove: ['Delete a message you sent', 'Press the bin under your message. Its answer and everything that came after go with it, so you can go on from an earlier point.'],
    newest: ['Only the newest answer stays', 'Try again or change your question, and the new answer takes the place of the old one. If you stop it halfway, you can bring the old one back.'],
    talk: ['A new conversation in a project', 'On the page of a project, start one beside the main chat. It knows the project and its files, but not what you said in the main chat.'],
    /** What the pictures show. */
    ask: 'Make a page about old lighthouses.',
    word: 'lighthouses',
    page: 'lighthouses.html',
    notes: 'notes.md',
  },

  search: ['Find the right message', 'Search takes you to the message with the words you looked for, and marks them. Press Enter to open your latest search.'],

  checks: ['Clearer page checks', 'An error keeps Play on hold until the page passes a new check. Open the steps to see what the agent skipped or couldn’t check offline.'],
  trouble: 'score is not defined (js/game.js, line 12)',
} as const
