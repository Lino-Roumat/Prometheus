// The words of the sprite maker: see src/games/SpriteMaker.tsx.

export const sprites = {
  /** The button above a game. */
  open: 'Change the sprites',
  title: 'Sprite maker',
  about: 'Choose a picture, change it if you like, and keep it in your game.',
  inGame: 'In your game',
  /** Whoever wasn't found in the code. A model puts the sprite in then. */
  else: 'Other',
  ready: 'Ready sprites',
  empty: 'Begin with an empty one',
  /** The pieces of the kit. Others keep the name the game gives them. */
  pieces: {
    hero: 'Hero', enemy: 'Enemy', coin: 'Coin', door: 'Door', key: 'Key', wall: 'Wall', back: 'Ground', spike: 'Spike', box: 'Box', goal: 'Goal', spring: 'Spring', heart: 'Heart',
  } as Record<string, string>,
  grid: (wide: number, high: number) => `The picture, ${wide} by ${high} pixels. Move with the arrow keys and draw with the space bar.`,
  walking: 'How it walks',
  tool: 'What to do',
  tools: { pen: 'Draw', fill: 'Fill', rub: 'Erase' },
  both: 'Both sides at once',
  undo: 'Undo',
  main: 'Its main colour',
  other: 'Another colour',
  colours: 'Colours to draw with',
  /** The four tones of the main colour, and what the other letters are. */
  tones: ['Light tone', 'Main tone', 'Dark tone', 'Darkest tone'],
  colour: (hex: string) => `Colour ${hex}`,
  name: 'Name',
  nameFor: (who: string) => `Name of the sprite for “${who}”`,
  own: 'my-sprite',
  keep: 'Keep it in the game',
  noPlace: 'There is no place for a sprite in this game. Ask the model to use the ready sprites first.',
  keepAsk: (title: string, name: string, who: string | null) => (who ? `Use the sprite “${name}” for “${who}” in “${title}”.` : `Keep the sprite “${name}” in “${title}”.`),
  keepSaid: (swap: string) => `Done. The sprite is in your game now.\n\n\`\`\`html\n${swap}\n\`\`\``,
  /** For a game that doesn't draw sprites yet. */
  none: 'This game draws its figures in another way so far. Choose a sprite, say who should look like it, and the model puts it in.',
  who: 'Who should look like this?',
  whoHint: 'the hero',
  ask: 'Ask for it',
  askWords: (look: string, who: string, own: boolean) => (own ? `Use the sprite '${look}' for ${who}. Its picture is in the code already.` : `Use the ready sprite '${look}' for ${who}.`),
}
