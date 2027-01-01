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
  smarterPlanning: ['Smarter planning', 'For bigger builds, open Plan to follow the work and What must work to see the checks. Small edits keep just the checklist.'],
  buildSteps: ['Lay out the board', 'Connect the cards', 'Run the checks'],
  preciseChecks: ['More accurate checks', 'What must work keeps changes like 1.5 to 15 and skips more repeats from earlier requests.'],
  focusedChecks: ['A checklist for each change', 'Open What must work to see what this request needs. Prometheus adds earlier checks only when the change could affect them.'],
  checklist: ['A simpler checklist', 'Open What must work in the activity to see the points and their results. The list is read-only, with no second title or Change button.'],
  repository: ['Repository work in one place', 'When a question continues the same answer, repository work stays in one card. Open a part to see its file details. A question alone adds no card.'],
  oneActivity: ['All activity in one click', 'Open the status to see every step, without a second history button. The checklist stays in the activity timeline.'],
  oneUsage: ['All usage by the message box', 'Hover, focus or tap the context ring to see the saved token counts, speed and timings. Under the answer, speed is just text.'],
  activityPoints: ['Deal the cards', 'Save the score'],
  usageModel: 'Qwen 4 35B',
} as const
