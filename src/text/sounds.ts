// The words of the sound maker: see src/games/SoundMaker.tsx.

export const sounds = {
  /** The button above a game. */
  open: 'Change the sounds',
  title: 'Sound maker',
  about: 'Choose what is heard when something happens, and keep it in your game.',
  /** For a game where we found no place for a sound. */
  none: 'Choose a sound, say when it should be heard, and the model puts it in.',
  inGame: 'In your game',
  /** What isn't in the list. A model finds its place then. */
  else: 'Other',
  ready: 'Ready sounds',
  music: 'Music',
  silent: 'Silent',
  /** What happens in a game of the kit. Pieces of the game's own keep the name it gives them. */
  kit: {
    start: 'Game starts', jump: 'Hero jumps', coin: 'Coin', heart: 'Heart', key: 'Key', enemy: 'Enemy beaten', hurt: 'Hero is hurt', spring: 'Spring',
    door: 'Next level', closed: 'Closed door', step: 'Step', box: 'Box is pushed', goal: 'Box in place', win: 'You win', lose: 'Game over',
  } as Record<string, string>,
  /** The same for any other game, with the name of the number that changes there. */
  up: (what: string) => `${what} goes up`,
  down: (what: string) => `${what} goes down`,
  jump: (who: string) => (who ? `${who} jumps` : 'Jump'),
  name: 'Name',
  nameFor: (what: string) => `Sound for “${what}”`,
  own: (name: string) => `my-${name}`,
  play: 'Play it',
  stop: 'Stop',
  wave: 'What the sound looks like',
  higher: 'Height',
  longer: 'Length',
  louder: 'Loudness',
  another: 'Another one like it',
  back: 'As it was',
  keep: 'Keep it in the game',
  noPlace: 'There is no place for a sound in this game. Ask the model for one instead.',
  keepAsk: (title: string, name: string, what: string) => (name ? `Use the sound “${name}” for “${what}” in “${title}”.` : `Make “${what}” silent in “${title}”.`),
  musicAsk: (title: string, name: string) => (name ? `Play the music “${name}” in “${title}”.` : `Take the music out of “${title}”.`),
  keepSaid: (swap: string) => `Done. You can hear it in your game now.\n\n\`\`\`html\n${swap}\n\`\`\``,
  when: 'When should it be heard?',
  whenHint: 'the hero finds a chest',
  ask: 'Ask for it',
  askWords: (name: string, when: string, own: boolean) => (own ? `Play the sound '${name}' when ${when}. It is in the code already.` : `Play the ready sound '${name}' when ${when}.`),
}
