// The same steps as in a linked project, with sample results.
import { Summary } from '../github/Work'
import type { Message, Step } from '../types'

const made = (items: [tool: string, shown: object, state?: Step['state']][]) => {
  const steps: Step[] = items.map(([tool, shown, state = 'done'], i) => ({
    id: String(i), round: 1, tool, shown, state, bodyAt: 0, thinkingAt: 0, totalMs: 20,
  }))
  return { body: '', thinking: '', steps } as unknown as Message
}

export const Reviewing = () => <Summary m={made([
  ['read_file', { path: 'src/game.js' }],
  ['read_file', { path: 'test/game.js' }],
  ['read_github', { part: 'checks', number: 7, count: 3, failed: 1 }],
  ['open_pull_request', {}, 'refused'],
])} />
