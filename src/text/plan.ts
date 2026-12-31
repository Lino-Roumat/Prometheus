// Words for the list of what must work in a game or app.

export const plan = {
  title: 'What must work',
  /** The points every game has. */
  own: {
    acts: 'You can move or act right after the start',
    again: 'After the end a new game can begin',
  } as Record<string, string>,
  planning: 'Writing down what must work',
  planned: (n: number) => `Wrote down what must work: ${n} points`,
  noPlan: 'Could not write a plan',
  checking: (name: string) => `Trying each point in ${name}`,
  works: (works: number, all: number) => (works === all ? `All ${all} points work` : `${works} of ${all} points work`),
  checked: (works: number, all: number, broken: number) => (broken ? `Tried ${all} points, ${broken} ${broken === 1 ? 'does' : 'do'} not work` : works === all ? `Tried ${all} points, all of them work` : `Tried ${all} points, nothing broken found`),
  unopened: 'Could not try the points just now',
  points: (n: number) => `${n} points`,
  is: { works: 'works', broken: 'doesn’t work', unclear: 'not sure', open: 'not tried yet' },
  unclearMore: 'Prometheus could not try this by itself. Please have a look yourself.',
  /** What a check measured. */
  measured: (before: string, after: string) => (before === after ? `It stayed at “${before}”.` : `It went from “${before}” to “${after}”.`),
  stuck: 'It never got that far.',
  why: (why: string) => `Probably because: ${why}`,
  change: 'Change',
  changeHint: 'The new list counts right away. What is added is built with the next check, or with your next message.',
  add: 'Add a point',
  remove: (point: string) => `Remove “${point}”`,
  point: (n: number) => `Point ${n}`,
}
