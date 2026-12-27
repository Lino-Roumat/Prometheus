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

  preserve: ['Get your previous answer back', 'If an answer cuts off after you edit a question or try again, choose Bring back the old answer to restore the previous conversation, including later messages.'],

  recovery: ['Test your backups', 'On this PC, open Manage backups to test a copy in a temporary profile. Check which project files are included and which originals you need to save separately.'],

  work: ['What happened in your repository', 'See the files your model read and changed, which commands it requested and what GitHub confirmed. Declined a send? Ask again to review the changes.'],
} as const
