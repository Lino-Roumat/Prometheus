// How it looks when Prometheus writes the plan and goes through it. See core/src/plan.

import { field, value, type Kind } from '../steps/field'
import { text } from '../text'
import { count, pointsOf } from './points'
import { List } from './List'

const t = text.plan

export const planKinds: Record<string, Kind> = {
  plan: { mood: 'list', icon: 'list', now: () => t.planning, line: (s) => (s.state === 'done' ? t.planned(pointsOf(s).length) : t.noPlan) },
  check_plan: {
    mood: 'test',
    icon: 'flask',
    now: (s) => t.checking(field(s, 'name') ?? text.eyes.game),
    line: (s) => {
      const points = pointsOf(s)
      return value(s, 'unopened') ? t.unopened : t.checked(count(points, 'works'), points.length, count(points, 'broken'))
    },
    more: (s) => pointsOf(s).length > 0 && <List points={pointsOf(s)} />,
  },
}
