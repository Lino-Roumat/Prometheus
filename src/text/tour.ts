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
  found: ['Conversations share what fits', 'In a project, a few lines that fit your question come along from its other conversations. Press a name to see them. To turn this off, open Settings, Memory.'],
  finish: ['Models finish long jobs', 'In a project with files, a model now takes up to 120 steps instead of 8, and can tick off a list. If Prometheus still has to stop it, you see why and can press Go on.'],
  question: 'What color is the hero?',
  heroes: 'Hero looks',
  colour: 'Blue, with three spikes.',
  parts: ['Draw the hero', 'Add a shop', 'Save the game'],
  frog: 'Make the hero a frog',
} as const
