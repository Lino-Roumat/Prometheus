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

  blocks: ['Better pieces for building games', 'Ask for a dungeon crawler, card game, RPG or rogue-lite. Prometheus can use tested pieces for maps, turns, fights, cards, items, quests and saves.'],
  oldKit: ['The old game kit is retired', 'Games that used the old engine no longer run here. Your code and saves are kept. New games use the pieces they need.'],
  timeline: ['A clearer activity timeline', 'The plan now stays in the work timeline. While thinking after earlier work, click the status to see every step, then open a thought or the plan.'],
  continuation: ['Questions stay in the same answer', 'When you answer a question card, Prometheus keeps working in the same timeline. Open the question step to see what you chose.'],
  continuationExample: ['What kind of trip?', 'A weekend in the mountains'],
} as const
