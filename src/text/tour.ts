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

  finish: ['Models finish long jobs', 'In a project with files, a model now takes up to 120 steps instead of 8, and can tick off a list. If Prometheus still has to stop it, you see why and can press Go on.'],
  drafts: ['Pick up an unsent message', 'On your PC, return to a chat or project after a restart to find your saved text. Attach files again before sending.'],
  allow: ['Go on after a review', 'A chat that is read-only after a review says so now. Ask for a change in your own words, or press Allow changes, and the model can work again.'],
  asks: ['You decide what stays', 'A model asks before it changes the instructions of a project. An online model also asks before it remembers something.'],
  parts: ['Draw the hero', 'Add a shop', 'Save the game'],
  typed: 'Make the button blue',
  project: 'Garden',
  instruction: 'Answer in short lists.',
} as const
