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

  sounds: ['Games you can hear', '37 sounds and 6 pieces of music come with Prometheus. New games play them by themselves. Say what you want, such as “play boss music” or “the coins should sound like a bell”.'],
  shaped: ['Make your own sounds', 'Press the small speaker above a game. Choose what should be heard when, change it by ear, and keep it. That works in most older games too, and needs no model.'],
  sprites: ['Real sprites for your games', 'New games come with pixel figures that walk: 49 heroes, monsters, things and grounds. Say what you want, such as “make the hero a wizard”.'],
  maker: ['Make your own sprites', 'Press the small ghost above a game. Choose a figure, change its pixels and colours, and keep it. That works in most older games too, and needs no model.'],
  own: ['Chats keep their facts apart', 'A repair changes the creation you meant, also when another chat has one with the same name. When a chat changes something from another one, its card says so.'],
  chart: 'Flowchart',
  knight: 'Knight abilities',
} as const
