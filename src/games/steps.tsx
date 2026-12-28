// How the steps of a model that makes a game look, see core/src/games.

import { field, lines, value, type Kind } from '../steps/field'
import { text } from '../text'

const t = text.games

export const gameKinds: Record<string, Kind> = {
  start_game: {
    mood: 'build',
    icon: 'gamepad',
    now: (s) => t.starting(field(s, 'kind') ?? ''),
    line: (s) => (s.state === 'done' ? t.started(field(s, 'kind') ?? '') : t.notStarted),
  },
  try_game: {
    mood: 'test',
    icon: 'gamepad',
    now: () => t.playing,
    line: (s) => (value(s, 'unopened') === true ? t.notOpened : s.state === 'done' ? t.played : t.broke),
    together: (all) => t.playedTimes(all.length),
    more: (s) => {
      const [trouble, returned] = [lines(s, 'trouble'), field(s, 'returned')]
      return (trouble.length > 0 || returned) ? (
        <>
          {trouble.map((w) => <div key={w}>{w}</div>)}
          {returned && <>{t.itReturned}<pre className="output">{returned}</pre></>}
        </>
      ) : null
    },
  },
}
