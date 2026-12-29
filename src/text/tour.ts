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

  receipt: ['Check what reached GitHub', 'If a submission loses its reply, choose Check GitHub in the project on your PC. Review the branch, pull request and local edits before deciding what to do next.'],
  backups: ['Retry a missed backup', 'Open Manage backups to see which manual copies still need the original drive. Reconnect it and retry the copy without making another snapshot.'],
  checkGame: ['Check a game before sharing', 'The share window now lists more files and sites a game may need. Try the saved file with the internet turned off before sending it.'],
  game: 'Coin Hop.html',
} as const
