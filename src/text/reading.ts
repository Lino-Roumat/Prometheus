// What the model reads, beside Nano: see src/chat/reading.ts.

const list = (all: string[]) => (all.length < 2 ? all.join('') : `${all.slice(0, -1).join(', ')} and ${all.at(-1)}`)
const LONG = 40
const short = (name: string) => (name.length > LONG ? `${name.slice(0, LONG).trimEnd()}…` : name)

export const reading = {
  /** With the question. */
  all: (things: string[]) => `Reading ${list(things)}`,
  message: 'your message',
  /** A model wrote it, because the person asked for it in another conversation. */
  request: 'the request',
  answers: 'your answers',
  job: 'its job',
  files: (names: string[]) => (names.length > 1 ? `${names.length} files` : short(names[0]!)),
  project: (n: number) => (n > 1 ? `${n} project files` : 'the project file'),
  skill: (name: string) => `the skill “${short(name)}”`,
  chats: (n: number) => `${n} other conversations`,
  /** `names` are ready for the middle of a sentence. */
  results: (names: string[]) => `what came back from ${names.length > 2 ? `${names.length} conversations` : list(names)}`,
  asked: (names: string[]) => (names.length > 1 ? `questions from ${names.length > 2 ? `${names.length} conversations` : list(names)}` : `a question from ${names[0]}`),
  reply: (from: string) => `the answer from ${from}`,
  /** While it works. */
  told: (names: string[]) => `Reading a message from ${names.length > 2 ? `${names.length} conversations` : list(names)}`,
  many: (n: number) => `Reading ${n} files`,
  found: 'Reading what it found',
  result: (n: number) => (n > 1 ? 'Reading the results' : 'Reading the result'),
  wrong: 'Reading what went wrong',
  no: 'Reading your answer',
  steps: 'Reading its list of steps',
}
