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

  decide: ['Threads ask the main chat', 'When a thread misses a decision, it asks the main chat instead of guessing. The main chat answers by itself, or asks you when only you can know.'],
  pass: ['Changes reach the others', 'Tell the main chat what changed and ask it to tell the others. Threads at work take it in, and quiet conversations know it with your next question there.'],
  found: ['Conversations share what fits', 'In a project, a few lines that fit your question come along from its other conversations. Press a name to see them. To turn this off, open Settings, Memory.'],
  finish: ['Models finish long jobs', 'In a project with files, a model now takes up to 120 steps instead of 8, and can tick off a list. If Prometheus still has to stop it, you see why and can press Go on.'],
  question: 'What color is the hero?',
  heroes: 'Hero looks',
  colour: 'Blue, with three spikes.',
  asks: 'What is the heroine called?',
  called: 'She is called Mira, in every scene.',
  thread: 'Opening scene',
  green: 'The hero is green now, not blue.',
  parts: ['Draw the hero', 'Add a shop', 'Save the game'],
} as const
