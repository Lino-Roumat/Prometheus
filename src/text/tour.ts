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

  plays: ['Prometheus plays your games first', 'Whenever a game is made or changed, also an older one, Prometheus plays it for some seconds before the answer ends. What is broken or can’t be read is repaired first.'],
  shots: ['See what it saw', 'Open the line “Played” above an answer to see pictures of your game, and what was wrong with it.'],
  second: ['Keep a second backup', 'On your PC, open Manage backups and choose a folder on another drive. Prometheus checks each new copy in a temporary profile.'],
  game: ['Make your own game', 'Choose a jumping game, one seen from above, or a puzzle. It works at once, also without internet, and you can play it right away.'],
  sliders: ['Change it while you play', 'Open the sliders under your game to make it faster or jump higher. Prometheus writes the numbers you like into the game.'],
  coach: ['Say what should change', 'Write your idea in the chat, such as “make the hero a frog”. The model builds one step at a time and suggests the next one. You need no experience.'],
  dungeon: 'dungeon.html',
  unread: 'The words “Gold 0” can’t be read, because they have nearly the same colour as what is behind them.',
  frog: 'Make the hero a frog',
} as const
