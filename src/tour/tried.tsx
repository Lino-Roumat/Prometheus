import { List } from '../plan/List'
import type { Is, Point } from '../plan/points'
import { text } from '../text'

const { points, floor } = text.tour
const FOUND: Is[] = ['works', 'broken', 'works', 'unclear']

const list = points.map((words, n): Point => ({
  text: words,
  own: null,
  is: FOUND[n]!,
  saw: FOUND[n] === 'broken' ? [{ what: '', is: 'broken', before: floor, after: floor, note: null }] : [],
  why: null,
}))

/** The list of what must work, after every point was tried. */
export const Tried = () => (
  <section className="plan-card">
    <header><h2>{text.plan.title}</h2><span className="muted">{text.plan.works(2, list.length)}</span></header>
    <List points={list} />
  </section>
)
