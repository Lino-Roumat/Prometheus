// The words for beginning a game, and for its sliders: see src/games.

const LIKE = {
  jump: ['Make the hero a frog', 'Add a third level', 'Make the enemies faster'],
  above: ['Make the hero a cat', 'Add a third level', 'Hide a treasure behind a wall'],
  puzzle: ['Make the boxes look like sheep', 'Add a harder level', 'Show how many steps are best'],
}

export const games = {
  make: 'Make a game',
  /** In the + of the message box. */
  add: ['Make a game', 'Begin with one that works already'],
  about: 'Choose one. You can play it at once, and then change it with your own words.',
  kinds: {
    jump: ['Jumping game', 'Run, jump and collect coins, seen from the side.'],
    above: ['Seen from above', 'Walk around, find the key and stay away from the enemies.'],
    puzzle: ['Puzzle', 'Push every box to its place, one step at a time.'],
  },
  other: 'Something else in mind? Just write what game you want in a chat.',
  /** What stands in the chat as asked. The command brings the coach. */
  ask: { jump: '/make-a-game Start with the jumping game.', above: '/make-a-game Start with the game seen from above.', puzzle: '/make-a-game Start with the puzzle.' },
  /** The answer. `page` is the game. */
  said: (kind: keyof typeof LIKE, page: string) =>
    `Here is your game. It works already. Press **Start** in the game to play.\n\n\`\`\`html\n${page}\n\`\`\`\n\nThe sliders under the game change how it feels while you play.\n\n**What should we change first?** One thing at a time works best, for example:\n\n${LIKE[kind].map((l) => `- “${l}”`).join('\n')}`,
  /** Under an answer that no model wrote. */
  ready: 'Ready',
  tried: (all: string) => `You set ${all}.`,
  one: (name: string, now: number) => `${name} to ${now}`,
  keep: 'Keep it in the game',
  keepAsk: (title: string, all: string) => `Keep these numbers in “${title}”: ${all}`,
  keepSaid: (swap: string) => `Done. The game begins with these numbers from now on.\n\n\`\`\`html\n${swap}\n\`\`\``,
}
