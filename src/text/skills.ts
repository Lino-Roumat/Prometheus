// The words of skills: their page, where new ones come from, and what stands in a chat. See src/skills.

const several = (n: number, one: string) => `${n} ${n === 1 ? one : `${one}s`}`

export const skills = {
  title: 'Skills',
  find: 'Find a skill',
  make: 'Make one',
  get: 'Get skills',
  none: 'No skill fits that.',
  empty: 'No skills yet',
  emptyAbout: 'A skill teaches a model how to do one kind of task. Get some from the list, or make your own.',
  yours: 'Made by you',
  more: (name: string) => `Options for ${name}`,
  /** The switch of one. */
  on: (name: string) => `Turn on ${name}`,
  menu: {
    use: 'Use it',
    read: 'Read it',
    change: 'Change it',
    newer: 'Look for a newer version',
    file: 'Save as a file',
    remove: 'Delete',
  },
  removeAsk: (name: string) => `Delete /${name}?`,
  removeOwn: 'You made this one, so it will be gone for good.',
  removeAgain: 'You can always get it again.',

  needs: { nothing: 'Works everywhere', folder: 'Needs a project with a folder', programs: 'Needs a project where programs may run' },
  /** The same on a small space. */
  needsShort: { nothing: '', folder: 'For projects', programs: 'For projects' },
  tooLong: (model: string) => `Too long for ${model}`,
  notes: {
    unix: 'Some of its programs are made for Mac and Linux and don’t start on Windows.',
    python: 'Its programs need Python on this PC.',
    node: 'Its programs need Node.js on this PC.',
    hooks: 'It wants to react to things by itself. Prometheus doesn’t do that part.',
    opening: 'It wants to run commands as soon as it opens. Prometheus doesn’t do that part.',
    connector: 'It uses connectors that Prometheus doesn’t have.',
  },
  alarmsTitle: 'Look at this first',
  alarmsAbout: 'People who mean harm write lines like these. Only get this skill when you trust where it comes from.',
  alarms: {
    fetches_program: 'Downloads a program and runs it',
    hidden_program: 'Hides what it runs',
    passwords: 'Goes where passwords or keys are kept',
    guards_off: 'Turns off what protects your PC',
    keeps_secret: 'Tells the model to keep something from you',
    sends_away: 'Sends something to a place on the web',
    unseen_letters: 'Holds letters that you can’t see',
    sealed: 'Holds a program that nobody can read',
  },

  /** One skill, open to read. */
  one: {
    by: (maker: string) => `Made by ${maker}`,
    from: { ready: 'From the list in Prometheus', own: 'Made by you', file: (name: string) => `From the file ${name}`, github: (repo: string) => `From ${repo} on GitHub` },
    alone: 'Start by itself',
    aloneAbout: 'A model may use it when your question fits. The answer shows it.',
    stays: 'Only for models on this PC',
    staysAbout: 'No online model gets to read it.',
    whole: 'All of it',
    short: 'Short form',
    shortAbout: 'Models on this PC get a short form that Prometheus wrote, because long texts slow them down.',
    words: 'What it tells the model',
    files: 'Its files',
    file: (size: number) => (size < 1000 ? several(size, 'byte') : size < 1_000_000 ? `${Math.round(size / 1000)} KB` : `${(size / 1_000_000).toFixed(1)} MB`),
    program: 'Program',
    sealed: 'This file holds no words that can be shown.',
    rights: 'A skill never gives a model more rights. Its programs only run inside your project’s folder, and only after you say yes each time.',
  },

  /** Where new ones come from. */
  shelf: {
    title: 'Get skills',
    about: 'These were read and tested for Prometheus. You can also bring one from the web or from a friend.',
    link: 'Paste a link from GitHub or skills.sh',
    look: 'Look',
    file: 'Open a file',
    looking: 'Reading it',
    back: 'Back to the list',
    from: (place: string) => `From ${place}`,
    found: (n: number) => `${several(n, 'skill')} here. Read one before you get it.`,
    get: 'Get',
    getThis: 'Get this skill',
    getMore: (n: number) => `Get these ${n} skills`,
    read: 'Read',
    have: 'You have it',
    alarms: (n: number) => (n === 1 ? '1 warning' : `${n} warnings`),
    getAll: (n: number) => `Get all ${n}`,
    getAllAsk: (n: number) => `Get all ${n} without reading them?`,
    getAllAbout: 'You have not read these yet. A skill tells models what to do, so get only what you trust.',
    getAllYes: 'Get them',
    needs: 'It sends the model on to these, so they come with it:',
    taken: (name: string) => `You have another skill called /${name}, so this one gets a new name.`,
    byCommand: 'Starts only when you type its command',
    byItself: 'Can start by itself when it fits',
    got: (names: string[]) => (names.length === 1 ? `You have /${names[0]} now` : `You have ${names.length} new skills now`),
    gotAbout: (name: string) => `Type /${name} in any message box, then what you want.`,
    more: 'Get more',
  },

  newer: {
    title: (name: string) => `Newer version of /${name}`,
    looking: 'Looking for a newer version',
    none: 'You have the newest version.',
    about: 'This is what is new. Nothing changes until you press Update.',
    files: (names: string[]) => `Changed files: ${names.join(', ')}`,
    update: 'Update',
    keep: 'Keep mine',
  },

  /** The person's own. */
  form: {
    title: 'Make a skill',
    change: (name: string) => `Change /${name}`,
    about: 'Write down once how you want something done. Then type its command whenever you need it.',
    name: 'Name',
    nameHint: 'weekend-trip',
    when: 'When to use it',
    whenHint: 'When I ask for a plan for a short trip',
    how: 'How to do it',
    howHint: '1. Ask how I travel and what I like.\n2. Plan each day in three parts.\n3. End with a list I can tick off.',
    command: (name: string) => `You will type /${name}`,
    write: 'Let Prometheus write it',
  },

  card: {
    title: 'Save this skill?',
    replace: (name: string) => `Change your skill /${name}?`,
    save: 'Save',
    try: 'Try it first',
    drop: 'Don’t save',
    saved: (name: string) => `Saved as /${name}`,
    dropped: 'You didn’t save this skill',
    again: 'Look at it again',
    open: 'Open',
  },

  /** In the message box. */
  box: {
    label: 'Skills',
    more: 'Get more skills',
    /** In the + menu. */
    add: ['Use a skill', 'A way of doing one kind of task'],
    staysAsk: (name: string) => `Send /${name} to an online model?`,
    staysAbout: 'A model on this PC wrote this skill in one of your chats. Until now no online model could read it.',
    staysYes: 'Send it',
  },

  /** In an answer. */
  step: {
    now: (name: string) => `Reading the skill “${name}”`,
    used: (name: string) => `Used the skill “${name}”`,
    file: (file: string, name: string) => `Read “${file}” of the skill “${name}”`,
    failed: 'Found no skill for this',
    without: 'Answer without it',
    withoutOne: (name: string) => `Answer without “${name}”`,
    done: (names: string[]) => `Answered without ${names.map((n) => `“${n}”`).join(' and ')}`,
  },
}
