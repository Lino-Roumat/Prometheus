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

  protect: ['Keep your next message', 'You can start typing while your previous message is sending. Your next draft stays in the box. Creations also opens faster in large libraries.'],
  resume: ['Pick up an interrupted task', 'Choose Resume task in the chat to continue with the saved request and recent steps. On PC, paste a GitHub repository link in a new chat to open it.'],
  review: ['Review a project without edits', 'Ask for a review to see which lines the model read and what it could not check. Ask for changes in a new message when you’re ready.'],
  coverage: 'Read-only review · tool activity',
  sample: 'src/cart.js · lines 12–36 of 80',
  gap: 'No project tests run.',
} as const
