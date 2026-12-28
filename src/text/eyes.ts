// Words for the games Prometheus plays by itself, and for the pictures it takes of them.

export const eyes = {
  playing: (name: string) => `Playing ${name}`,
  played: (name: string) => `Played ${name}, all fine`,
  broken: (name: string, problems: number) => `Played ${name} and found ${problems === 1 ? '1 problem' : `${problems} problems`}`,
  lost: (name: string) => `The change to ${name} didn’t fit`,
  lostMore: 'The lines to change are not in it exactly like that, so nothing was changed. Prometheus asked the model to write the change again.',
  unopened: (name: string) => `Could not play ${name} just now`,
  looking: 'Looking at the pictures',
  fine: 'Looked at the pictures, nothing looks wrong',
  found: 'Looked at the pictures and saw something',
  unsure: 'This model can’t judge pictures well enough',
  unsureMore: 'Prometheus showed it four pictures of known games, and it was wrong about at least one. So it isn’t asked about your games. Prometheus still plays them and measures what it can.',
  notLooked: 'Could not look at the pictures',
  game: 'the game',
  /** What the pictures show, for whoever can't see them. */
  shots: ['The game right after its start', 'The game after some seconds of playing', 'The game later on'],
  larger: 'Show it larger',
  smaller: 'Show it smaller',
}
