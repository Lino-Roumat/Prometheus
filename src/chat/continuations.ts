import { ASK, askedIn } from '../cards/shapes'
import type { Message } from '../types'

/** These are references into the saved line, not a joined Message: tool and Craft offsets
 * start again at zero in every record, and operations still address their original IDs. */
export interface EarlierPart { m: Message; marker: Message; question: string; skill: boolean }
export interface ChatTurn { first: string; m: Message; earlier: EarlierPart[]; end: number }

export function chatTurns(messages: Message[]): ChatTurn[] {
  const turns: ChatTurn[] = []
  for (let i = 0; i < messages.length; i++) {
    let m = messages[i]!
    const first = m.id
    const earlier: EarlierPart[] = []
    while (m.role === 'assistant') {
      const marker = messages[i + 1], next = messages[i + 2]
      if (marker?.role !== 'user' || marker.writtenBy !== 'answers' || next?.role !== 'assistant'
        || marker.parentId !== m.id || next.parentId !== marker.id || m.chatId !== next.chatId || m.chatId !== marker.chatId) break
      const question = m.steps.findLast(s => s.tool === ASK && s.state === 'done')
      if (!question) break
      const { questions, answers } = askedIn(question)
      if (!questions.length || answers.length !== questions.length) break
      const skill = messages[i - 1]?.skill?.name
      earlier.push({ m, marker, question: question.id, skill: !!skill && !m.without.includes(skill) })
      i += 2
      m = next
    }
    turns.push({ first, m, earlier, end: i })
  }
  return turns
}
