import { TO_DO, ToDo } from '../agent/ToDo'
import { text } from '../text'
import type { Message } from '../types'
import { Nano } from '../ui/Nano'

const { boat, boatFile } = text.tour
const { all, message, files } = text.chat.reads
const parts = boat.map((name, n) => ({ name, done: n === 0 }))
const answer = { place: 'local', steps: [{ tool: TO_DO, state: 'done', shown: { parts } }] } as unknown as Message

/** An answer at work: what it reads, and its list with the step it is on. */
export const Doing = () => (
  <>
    <div className="status"><Nano mood="read" size={52} place="local" /><span data-live="true">{all([message, files([boatFile])])}</span></div>
    <ToDo m={answer} live moves />
  </>
)
