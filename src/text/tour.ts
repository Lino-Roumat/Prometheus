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

  skills: {
    type: ['Type / to use a skill', 'A skill teaches a model one kind of task. Write /grill-me and your plan, and it asks you hard questions until nothing is open. This works on your phone, too.'],
    alone: ['A skill can start by itself', 'When your question fits one, the answer shows which skill it used. One click gives you the answer again without it.'],
    page: ['Get, turn off and delete skills', 'You have 17 already. Get skills brings more, from a link or a file, and you can read all of it first. The switch on each one turns it off.'],
    own: ['Make your own', 'Did something go well? Write “Save this as a skill”. You look it over first, and nothing is saved without your click.'],
    /** What the pictures show. */
    list: [
      ['flame', 'grill-me', 'Asks you hard questions about a plan until no decision is left open.'],
      ['bulb', 'brainstorming', 'Finds out what you really want before anything gets built.'],
      ['pen', 'humanizer', 'Rewrites a text so that it doesn’t sound like an AI wrote it.'],
    ],
    ask: 'Make my speech for Saturday sound more like me.',
    used: 'humanizer',
    trip: 'weekend-trip',
    when: 'When I ask for a plan for a short trip',
  },

  resume: ['Pick up an interrupted task', 'Choose Resume task in the chat to continue with the saved request and recent steps. On PC, paste a GitHub repository link in a new chat to open it.'],
  review: ['Review a project without edits', 'Ask for a review to see which lines the model read and what it could not check. Ask for changes in a new message when you’re ready.'],
  coverage: 'Read-only review · tool activity',
  sample: 'src/cart.js · lines 12–36 of 80',
  gap: 'No project tests run.',
} as const
