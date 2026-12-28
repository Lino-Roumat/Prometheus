// What is heard when a game says nothing about it. The app reads this too: see src/games/heard.ts.

/** The pieces, and what else can happen. */
export const NOISES: Record<string, string> = {
  start: 'start', jump: 'jump', coin: 'coin', heart: 'heal', key: 'key', enemy: 'squash', hurt: 'hurt', spring: 'spring',
  door: 'level', closed: 'no', step: 'step', box: 'push', goal: 'place', win: 'win', lose: 'lose',
}
