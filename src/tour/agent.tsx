// The same steps as in a linked project, with sample results.
import { ToDo } from '../agent/ToDo'
import { Steps } from '../steps/Steps'
import { text } from '../text'
import type { Message, Step } from '../types'

const t = text.tour.tries

const made = (items: [tool: string, shown: object, state?: Step['state']][]) => {
  const steps: Step[] = items.map(([tool, shown, state = 'done'], i) => ({
    id: String(i), round: 1, tool, shown, state, bodyAt: 0, thinkingAt: 0, totalMs: 20,
  }))
  return { body: '', thinking: '', steps } as unknown as Message
}

const Example = ({ items }: { items: Parameters<typeof made>[0] }) => (
  <div className="answer"><Steps m={made(items)} live={false} thinking={false} /></div>
)

export const Trying = () => <Example items={[
  ['try_page', { path: 'index.html', trouble: [t.trouble] }, 'failed'],
  ['edit_file', { path: 'js/game.js', added: 1, removed: 1 }],
  ['try_page', { path: 'index.html', trouble: [] }],
]} />

export const Listing = () => <ToDo live m={made([['to_do', { began: true, parts: t.steps.map((name, n) => ({ name, done: n < 2 })) }]])} />

export const Fetching = () => (
  <>
    <p className="question">{t.ask}</p>
    <Example items={[['more_tools', { for: 'quiz' }]]} />
  </>
)
