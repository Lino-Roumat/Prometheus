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

  continuation: ['Questions stay in the same answer', 'When you answer a question card, Prometheus keeps working in the same timeline. Open the question step to see what you chose.'],
  continuationExample: ['What kind of trip?', 'A weekend in the mountains'],
  mobilePlay: ['Play on your phone', 'Open offline HTML games from their Play card on your phone. The original project stays untouched, and keyboard games can get touch buttons.'],
  mobilePlayExample: 'Tiny Dungeon',
  smarterPlanning: ['Smarter planning', 'For bigger builds, open Plan to follow the work and What must work to see the checks. Small edits keep just the checklist.'],
  buildSteps: ['Lay out the board', 'Connect the cards', 'Run the checks'],
  repositoryTimeline: ['Repository work in the timeline', 'Open the activity, then Repository work, to see a recap of reads, commands and checks. What changed still holds the file changes and undo.'],
  oneActivity: ['All activity in one click', 'Open the status to see every step, without a second history button. The checklist stays in the activity timeline.'],
  oneUsage: ['All usage by the message box', 'Hover, focus or tap the context ring to see the saved token counts, speed and timings. Under the answer, speed is just text.'],
  activityPoints: ['Deal the cards', 'Save the score'],
  usageModel: 'Qwen 4 35B',
} as const
