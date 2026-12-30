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

  gameThreads: ['Threads in chats with a game', 'Every chat of a project can start threads, now also one with a game in it. Try “Use one thread for each hero”. Before, a model on your PC said that it can’t.'],
  large: ['Browse large collections', 'Use Show more crafts to see the next group. If you archive the original, you can still open the copy you saved in a project.'],
  firstAnswer: ['Your first answer', 'No model yet? Follow the setup link in the message box. With a cloud model, open the question above your message to see what the service can receive.'],
  decisions: ['Decisions across chats', 'Ask about character colours in another chat of your project. Name the game to narrow the results. Only the current conversation versions count.'],
  recovery: ['Bring your work with you', 'Exports include your chats, projects, memories and skills. Prometheus keeps an unsaved instruction draft when you leave Settings. Linked folders stay linked to their original PC and extracted document text is included.'],
} as const
