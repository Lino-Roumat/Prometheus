// The words about the conversations of a project: the work they share out, what they say to each other, and branches.

/** At the beginning of a sentence. */
const start = (words: string) => words.charAt(0).toUpperCase() + words.slice(1)
const count = (n: number, one: string) => `${n} ${one}${n === 1 ? '' : 's'}`

export const threads = {
  title: 'Conversations',
  tree: (project: string) => `Conversations in ${project}`,
  unfold: (project: string) => `Show the conversations in ${project}`,
  fold: (project: string) => `Hide the conversations in ${project}`,
  newAbout: 'Every conversation here knows the instructions and files of the project and what was made in it. They can start threads for larger work, and ask and tell each other things.',
  newPlaceholder: 'Start a new conversation',
  none: 'Nothing yet. Your first question starts one.',
  all: (n: number) => `Show all ${n}`,
  stands: { asks: 'Needs you', failed: 'Didn’t work', working: 'Working', wonders: 'Waits for an answer', waiting: 'Waiting its turn', stopped: 'Stopped', done: 'Done' },

  branch: 'Branch',
  branchHere: 'Branch from here',
  branched: 'Branched from',
  branchedAbout: 'What you write below stays out of the original.',

  ask: {
    title: (n: number) => (n === 1 ? 'Start this thread?' : `Start these ${n} threads?`),
    why: (model: string, cloud: boolean) => (cloud ? `They work with ${model}, a cloud model.` : `They work with ${model} and take turns on your PC.`),
    back: 'What they find comes back here by itself.',
    take: (name: string) => `Include ${name}`,
    read: (name: string) => `What ${name} should do`,
    over: (most: number, names: string[]) => `${most} at once is the most. ${names.join(', ')} can follow later.`,
    goesOn: 'Goes on in the conversation that is there',
    start: (n: number) => `Start ${count(n, 'thread')}`,
    no: 'Not now',
  },

  started: 'Threads that were started',
  stopAll: 'Stop all',
  goOn: 'Go on',

  /** What conversations say to each other: a closed line, and behind it who said what to whom, and why. */
  between: {
    /** In the middle of a sentence. */
    other: 'another conversation',
    named: (title: string) => `“${title}”`,
    open: 'Open',
    openOf: (who: string) => `Open: ${who}`,
    job: (by: string) => `Job from ${by}`,
    jobHere: (by: string) => `${start(by)} gave this conversation a job`,
    jobWhy: 'The work was shared out. What this conversation finds goes back there by itself.',
    wonders: (n: number) => (n === 1 ? 'A thread asked for a decision' : `${n} threads asked for a decision`),
    askedHere: (name: string) => `“${name}” asked this conversation`,
    wondersWhy: 'They could not decide this alone. The answer below goes back to them, and they go on.',
    asked: (who: string) => `Asked ${who}`,
    askedWaits: (who: string) => `Asked ${who} and waits for the answer`,
    askedBy: (who: string) => `This conversation asked ${who}`,
    askedWhy: 'It needed this decision to go on.',
    askedWaitsWhy: 'It needs this decision to go on. The answer comes here by itself.',
    decided: (who: string) => `Answer from ${who}`,
    answeredHere: (who: string) => `${start(who)} answered this conversation`,
    decidedWhy: 'This conversation had asked, because it could not decide this alone.',
    nobody: 'Nobody could answer this conversation',
    nobodyWhy: 'So it chooses by itself, and says what it chose.',
    told: (who: string | null) => `Told by ${who ?? 'other conversations'}`,
    toldHere: (who: string) => `${start(who)} told this conversation`,
    toldWhy: 'So that this conversation knows it too. It went to the model with the question here.',
    back: (n: number, notDone: number) => `${n === 1 ? 'A thread' : `${n} threads`} came back${notDone ? `, ${notDone === n ? 'not finished' : `${notDone} not finished`}` : ''}`,
    cameBack: (name: string) => `“${name}” gave its result to this conversation`,
    notDone: (name: string) => `“${name}” did not finish`,
    backWhy: 'This conversation had given them work. The answer below puts it together.',
    found: (n: number) => `Used ${n === 1 ? 'another conversation' : `${n} other conversations`}`,
    youIn: (name: string) => `You wrote in ${name}`,
    answerIn: (name: string) => `Prometheus answered in ${name}`,
    foundWhy: 'These words fit your question, so they went to the model with it.',
  },

  steps: {
    giving: 'Sharing out the work',
    gave: (n: number) => `Started ${count(n, 'thread')}`,
    refused: 'Did not start any threads',
    couldNot: 'Could not start threads',
    reading: (name: string) => (name ? `Reading “${name}”` : 'Reading a thread'),
    read: (name: string) => `Read “${name}”`,
    notRead: (name: string) => `Could not read “${name}”`,
    searching: (words: string) => (words ? `Looking for “${words}” in the other conversations` : 'Looking in the other conversations'),
    searched: (words: string) => (words ? `Looked for “${words}” in the other conversations` : 'Looked in the other conversations'),
    in: (names: string[]) => `Found in ${names.map((n) => `“${n}”`).join(', ')}`,
    notSearched: 'Could not look in the other conversations',
    asking: 'Asking for a decision',
    asked: 'Asked for a decision',
    notAsked: 'Could not ask for a decision',
    telling: 'Telling the other conversations',
    told: (names: string[], n: number) => (names.length && names.length <= 3 ? `Told ${names.map((x) => `“${x}”`).join(', ')}` : `Told ${count(n, 'conversation')}`),
    notTold: 'Told nobody',
  },
}
