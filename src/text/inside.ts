// The words for what a model does in Prometheus itself: see src/inside.

import { when } from './projects'

const count = (n: number, one: string, many = `${one}s`) => `${n} ${n === 1 ? one : many}`

type What = 'conversation' | 'project' | 'craft' | 'creation' | 'file' | 'skill' | 'memory' | 'setting' | 'model' | 'connector'
/** What there is one of, and several. */
const NAMES: Record<What, [string, string]> = {
  conversation: ['chat', 'chats'], project: ['project', 'projects'], craft: ['craft', 'crafts'],
  // the name of a craft in answers from before 1.42
  creation: ['craft', 'crafts'], file: ['file', 'files'], skill: ['skill', 'skills'],
  memory: ['thing it remembers', 'things it remembers'], setting: ['setting', 'settings'], model: ['model', 'models'], connector: ['connector', 'connectors'],
}
const names = (what: string, n: number) => NAMES[what as What]?.[n === 1 ? 0 : 1] ?? ''

const settings: Record<string, string> = {
  theme: 'Theme', text_size: 'Text size', animation: 'Animate Nano', show_work: 'Show work while answering', show_versions: 'Show version history', effort_for_new_conversations: 'Effort for new chats',
  web_search_in_new_conversations: 'Web search in new chats', memory: 'Memory', memory_for_cloud_models: 'Memory for cloud models', look_in_other_conversations: 'Look in other conversations', automatic_updates: 'Automatic updates', ask_before_changing_conversations: 'Ask before changing chats', model_for_new_conversations: 'Model for new chats',
}
const values: Record<string, string> = { on: 'On', off: 'Off', light: 'Light', dark: 'Dark', windows: 'Same as Windows', small: 'Small', medium: 'Medium', large: 'Large', low: 'Low', high: 'High', xhigh: 'X-High', max: 'Max', never: 'Never', create_and_delete: 'Creating and deleting', always: 'Always' }

export const inside = {
  label: 'What was done in Prometheus',
  open: 'Open',
  openSettings: 'Open settings',
  undo: 'Undo',
  undone: 'Taken back',
  yours: 'Only you can do this',
  /** Over the first message of a chat that a model began. */
  asked: 'Written by Prometheus, because you asked for this chat',

  /** Beside Nano and in the list of steps, while it works. */
  now: {
    look: (what: string) => ({ conversations: 'Looking at your chats', projects: 'Looking at your projects', crafts: 'Looking at your crafts', creations: 'Looking at your crafts', skills: 'Looking at your skills', memory: 'Looking at what it remembers', settings: 'Looking at your settings', models: 'Looking at your models', connectors: 'Looking at your connectors' })[what] ?? 'Looking around in Prometheus',
    add: 'Adding it',
    change: 'Changing it',
    remove: 'Tidying up',
    update: 'Looking for a new version',
  },
  looked: (what: string) => ({ conversations: 'Looked at your chats', projects: 'Looked at your projects', crafts: 'Looked at your crafts', creations: 'Looked at your crafts', skills: 'Looked at your skills', memory: 'Looked at what it remembers', settings: 'Looked at your settings', models: 'Looked at your models', connectors: 'Looked at your connectors' })[what] ?? 'Looked around in Prometheus',
  notDone: 'Could not do it',
  refused: 'You said no, so nothing was changed',
  same: 'It was like that already',
  newest: 'It is the newest version already',
  version: (v: string) => `Got version ${v}`,

  /** What was done, in a few words. The name stands under it. */
  added: { conversation: 'Started a chat', project: 'Made a project', file: 'Added a file to the project', skill: 'Wrote a skill', memory: 'Remembered' } as Record<string, string>,
  addedTo: (place: string) => `Added a file to ${place}`,
  changed: (what: string, field: string, to: string) =>
    ({
      name: `Renamed the ${names(what, 1)}`, pinned: to === 'true' || to === 'on' ? 'Pinned' : 'Unpinned', project: to === 'none' ? 'Taken out of its project' : `Moved to ${to}`, model: `Now uses ${to}`, effort: `Reasoning effort: ${values[to] ?? to}`,
      web_search: to === 'true' || to === 'on' ? 'Web search on' : 'Web search off', about: 'Changed what the project is about', instructions: 'Changed the instructions', add_to_instructions: 'Added to the instructions', icon: 'Changed the icon', colour: 'Changed the colour',
      main_conversation: 'Began a new main chat', text: 'Changed what it remembers', favourite: to === 'true' || to === 'on' ? 'Added to your favourites' : 'Taken out of your favourites', in_list: to === 'true' || to === 'on' ? 'Added to your models' : 'Taken out of your models',
      running: to === 'true' || to === 'on' ? 'Started' : 'Stopped', on: to === 'true' || to === 'on' ? 'Turned on the skill' : 'Turned off the skill',
      by_itself: to === 'true' || to === 'on' ? 'The skill may start by itself' : 'The skill waits for its command',
    })[field] ?? `Changed the ${names(what, 1)}`,
  setting: (name: string) => settings[name] ?? name,
  value: (to: string) => values[to] ?? to,
  removed: (what: string, how: string, n: number) => {
    const all = n === 1 ? `the ${names(what, 1)}` : count(n, ...(NAMES[what as What] ?? ['', '']))
    if (what === 'memory') return n === 1 ? 'Forgot this' : `Forgot ${n} things`
    if (what === 'connector') return 'Disconnected'
    return `${how === 'archive' ? 'Archived' : how === 'bring_back' ? 'Brought back' : 'Deleted'} ${all}`
  },

  ask: {
    title: (what: string, how: string, n: number) => {
      const all = n === 1 ? `this ${names(what, 1)}` : `these ${n} ${names(what, n)}`
      if (what === 'memory') return n === 1 ? 'Forget this?' : `Forget these ${n} things?`
      if (what === 'connector') return n === 1 ? 'Disconnect this?' : 'Disconnect these?'
      return `${how === 'archive' ? 'Archive' : 'Delete'} ${all}?`
    },
    why: (what: string, how: string, n: number) => {
      const [it, is] = n === 1 ? ['it', 'It stays'] : ['them', 'They stay']
      return how === 'archive'
        ? `Out of your lists, but not lost. You find ${it} in the archive, and can bring ${it} back at any time.`
        : ({
            conversation: `Gone for good, with everything made in ${it}. ${is} in any daily or pre-update backups made while it existed.`,
            project: `Gone for good, with all chats in ${it}, everything made in them, the files, the instructions and what was remembered about ${it}. A folder on your PC and a repository on GitHub stay as they are.`,
            craft: `Out of every list for good. The answer that made ${it} stays in its chat, and a project keeps its file.`,
            skill: n === 1 ? 'One you made yourself is gone for good. Any other you can get again.' : 'Those you made yourself are gone for good. The others you can get again.',
            file: `The project will no longer have ${it}. What you added yourself is still on your PC. What Prometheus wrote there leaves your crafts too.`,
            memory: 'Prometheus will no longer know this. You can still take it back below the answer.',
            connector: 'The sign-in or key is removed from this PC. Your chats stay.',
          })[what] ?? ''
    },
    here: (what: string) => (what === 'project' ? 'The chat you are in now belongs to it, and closes when it is deleted.' : 'You are in one of these chats now. It closes when it is deleted.'),
    take: (name: string) => `Include ${name}`,
    about: (a: { at?: number; chats?: number; files?: number; kind?: string; project?: string } | null): string =>
      a ? [a.kind, a.project, a.chats !== undefined && count(a.chats, 'chat'), a.files ? count(a.files, 'file') : '', a.at && when(a.at)].filter(Boolean).join(', ') : '',
    yes: (what: string, how: string, n: number, of: number) => {
      const word = what === 'memory' ? 'Forget' : what === 'connector' ? 'Disconnect' : how === 'archive' ? 'Archive' : 'Delete'
      return of > 1 ? `${word} ${n}` : word
    },
    no: (n: number) => (n === 1 ? 'Keep it' : 'Keep them'),
    toCloud: 'Go on with a cloud model?',
    toCloudWhy: (model: string, service: string) => `${model} runs online. New messages, attachments and project files can go to ${service}. Local replies stay on this device.`,
    toCloudNew: (model: string, service: string) => `${model} runs online. This first message goes to ${service} and leaves your PC.`,
    model: 'Model',
    first: 'First message',
    toCloudYes: 'Use it',
    autoTitle: 'Turn on automatic updates?',
    autoWhy: 'Prometheus will download new versions and can install them the next time it opens.',
    autoYes: 'Turn on',
    autoNo: 'Keep off',
    newChat: 'Start this chat?',
    newChatWhy: 'It is answered right away, and stays in your list.',
    newChatYes: 'Start it',
    notNow: 'Not now',
    chatName: 'Name',
    project: 'Project',
    tell: (n: number) => (n === 1 ? 'Write to this chat?' : `Write to these ${n} chats?`),
    tellWhy: 'The message goes along with your next question there, or right away when an answer is being written.',
    tellYes: 'Send',
    tellTo: 'To',
    tellWhat: 'Message',
    askLess: 'Ask you less often?',
    askLessWhy: (to: string) => (to === 'never' ? 'Models could then create, delete and write to chats without your yes. A deleted chat is gone for good, except from your backups.' : 'Models could then write to chats that are already there without your yes. Creating and deleting would still need it.'),
    askLessYes: 'Ask less',
    askLessNo: 'Keep asking',
    memoryCloud: 'Let cloud models read what Prometheus remembers?',
    memoryCloudWhy: 'What it remembers about you then goes to the online service of a cloud model with each question. Until now it stayed on your PC.',
    memoryCloudYes: 'Allow',
    memoryCloudNo: 'Keep it here',
    addInstructions: (project: string) => `Add to the instructions of ${project}?`,
    newInstructions: (project: string) => `Change the instructions of ${project}?`,
    instructionsWhy: 'Every chat in this project follows them from its next question on.',
    added: 'Added',
    becomes: 'New',
    nothing: 'No instructions',
    remember: 'Remember this?',
    changeFact: 'Change what Prometheus remembers?',
    rememberWhy: 'It is used in later chats. You can change it on the Memory page at any time.',
    fact: 'Fact',
    was: 'Until now',
    add: 'Add',
    change: 'Change',
    leave: 'Leave it as it is',
    rememberYes: 'Remember',
    rememberNo: 'Don’t remember',
  },
}
