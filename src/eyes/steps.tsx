// How it looks when Prometheus plays a game it made, and when the model looks at the pictures. See core/src/eyes.

import { field, value, type Kind } from '../steps/field'
import { text } from '../text'
import type { Step } from '../types'
import { Shots, shotsOf } from './Shots'

const t = text.eyes
const name = (s: Step) => field(s, 'name') ?? t.game
const problems = (s: Step) => (Array.isArray(value(s, 'trouble')) ? (value(s, 'trouble') as unknown[]).map(String) : [])

export const eyeKinds: Record<string, Kind> = {
  play_game: {
    mood: 'test',
    icon: 'eye',
    now: (s) => t.playing(name(s)),
    line: (s) => (value(s, 'lost') ? t.lost(name(s)) : value(s, 'unopened') ? t.unopened(name(s)) : problems(s).length ? t.broken(name(s), problems(s).length) : t.played(name(s))),
    more: (s) => (value(s, 'lost') ? t.lostMore : (problems(s).length > 0 || shotsOf(s).length > 0) && (
      <>
        {problems(s).map((w) => <div key={w}>{w}</div>)}
        <Shots ids={shotsOf(s)} />
      </>
    )),
  },
  look_at_game: {
    mood: 'read',
    icon: 'eye',
    now: () => t.looking,
    line: (s) => (s.state === 'failed' ? t.notLooked : value(s, 'able') === false ? t.unsure : field(s, 'found') ? t.found : t.fine),
    more: (s) => (value(s, 'able') === false ? t.unsureMore : field(s, 'found')),
  },
}
