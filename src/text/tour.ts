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

  game: ['Make your own game', 'Choose a jumping game, one seen from above, or a puzzle. It works at once, also without internet, and you can play it right away.'],
  sliders: ['Change it while you play', 'Open the sliders under your game to make it faster or jump higher. Prometheus writes the numbers you like into the game.'],
  coach: ['Say what should change', 'Write your idea in the chat, such as “make the hero a frog”. The model builds one step at a time and suggests the next one. You need no experience.'],
  drafts: ['Pick up an unsent message', 'On your PC, return to a chat or project after a restart to find your saved text. Attach files again before sending.'],
  allow: ['Go on after a review', 'A chat that is read-only after a review says so now. Ask for a change in your own words, or press Allow changes, and the model can work again.'],
  asks: ['You decide what stays', 'A model asks before it changes the instructions of a project. An online model also asks before it remembers something.'],
  typed: 'Make the button blue',
  frog: 'Make the hero a frog',
  project: 'Garden',
  instruction: 'Answer in short lists.',
} as const
