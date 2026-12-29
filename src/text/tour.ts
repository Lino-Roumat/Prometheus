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

  backups: ['Retry a missed backup', 'Open Manage backups to see which manual copies still need the original drive. Reconnect it and retry the copy without making another snapshot.'],
  checkGame: ['Check a game before sharing', 'The share window now lists more files and sites a game may need. Try the saved file with the internet turned off before sending it.'],
  share: ['Give your game to others', 'Press the share button above a game. Check the listed files and sites before sharing the saved game. Five short steps show how to put it online for free.'],
  game: 'Coin Hop.html',
} as const
