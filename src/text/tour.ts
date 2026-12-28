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

  sprites: ['Real sprites for your games', 'New games come with pixel figures that walk: 49 heroes, monsters, things and grounds. Say what you want, such as “make the hero a wizard”.'],
  maker: ['Make your own sprites', 'Press the small ghost above a game. Choose a figure, change its pixels and colours, and keep it. That works in most older games too, and needs no model.'],
  own: ['Chats keep their facts apart', 'A repair changes the creation you meant, also when another chat has one with the same name. When a chat changes something from another one, its card says so.'],
  plays: ['Prometheus plays your games first', 'Whenever a game is made or changed, also an older one, Prometheus plays it for some seconds before the answer ends. What is broken or can’t be read is repaired first.'],
  shots: ['See what it saw', 'Open the line “Played” above an answer to see pictures of your game, and what was wrong with it.'],
  chart: 'Flowchart',
  knight: 'Knight abilities',
  dungeon: 'dungeon.html',
  unread: 'The words “Gold 0” can’t be read, because they have nearly the same colour as what is behind them.',
} as const
