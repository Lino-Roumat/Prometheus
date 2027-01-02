// Every word on the screen. Another language is another file with the same names.

import { agent } from './agent'
import { archive } from './archive'
import { cards } from './cards'
import { creations } from './creations'
import { eyes } from './eyes'
import { files } from './files'
import { links } from './links'
import { games } from './games'
import { share } from './share'
import { sounds } from './sounds'
import { sprites } from './sprites'
import { github } from './github'
import { going } from './going'
import { inside as insideWords } from './inside'
import { max } from './max'
import { memory } from './memory'
import { panel } from './panel'
import { phone } from './phone'
import { plan } from './plan'
import { play } from './play'
import { projects } from './projects'
import { skills } from './skills'
import { split } from './split'
import { threads } from './threads'
import { tour } from './tour'
import { tryOut } from './max'
import { reading } from './reading'
import { recovery } from './recovery'
import { updates } from './updates'
import { web } from './web'
import { steps } from './steps'
import { stuck } from './stuck'

const seconds = (ms: number) => {
  const s = Math.max(1, Math.round(ms / 1000))
  if (s < 60) return s === 1 ? '1 second' : `${s} seconds`
  const m = Math.floor(s / 60)
  return `${m} min ${s % 60} s`
}
const count = (n: number, one: string, many = `${one}s`) => `${n} ${n === 1 ? one : many}`

export const en = {
  agent,
  archive,
  cards,
  creations,
  eyes,
  files,
  links,
  games,
  share,
  sounds,
  sprites,
  github,
  going,
  did: insideWords,
  max,
  tryOut,
  memory,
  panel,
  phone,
  plan,
  play,
  projects,
  skills,
  split,
  threads,
  tour,
  recovery,
  updates,
  web,
  steps,
  stuck,
  app: 'Prometheus',
  close: 'Close',
  cancel: 'Cancel',
  save: 'Save',
  copy: 'Copy',
  copied: 'Copied',
  openLink: 'Open link',
  copyLink: 'Copy link',
  /** Of a zip: the files that can be read, and all of them. */
  inside: ([read, all]: [number, number]) => (read === all ? count(all, 'file') : `${read} of ${count(all, 'file')}`),
  minimize: 'Minimize',
  maximize: 'Maximize',

  side: {
    label: 'Main',
    newChat: 'New chat',
    search: 'Search',
    settings: 'Settings',
    pinned: 'Pinned',
    recent: 'Recent chats',
    empty: 'Your chats will appear here.',
    more: (title: string) => `Options for ${title}`,
    rename: 'Rename',
    pin: 'Pin',
    unpin: 'Unpin',
    remove: 'Delete',
    removeAsk: 'Delete this chat?',
    removeAbout: (title: string, folder?: string | null) => `“${title}” will be gone for good, with everything made in it. It can remain in daily, pre-update and manual backups.${folder ? ` The files stay on your PC, in ${folder}.` : ''}`,
    name: 'Chat name',
    busy: 'Answering',
  },

  search: {
    title: 'Search your workspace',
    placeholder: 'Search your chats, files and more',
    type: 'Content type',
    project: 'Filter by project',
    date: 'Filter by date',
    projects: 'All projects',
    kinds: { all: 'All types', chat: 'Chats', message: 'Messages', project: 'Projects', document: 'Documents', note: 'Notes', creation: 'Crafts' },
    labels: { chat: 'Chat', message: 'Message', project: 'Project', document: 'Document', note: 'Note', creation: 'Craft' },
    dates: { any: 'Any time', today: 'Today', week: 'Last 7 days', month: 'Last 30 days', range: 'Date range' },
    from: 'From',
    to: 'Through',
    looking: 'Searching Crafts…',
    none: 'Nothing found. Try fewer or other words.',
  },

  home: {
    title: ['What are we', 'making today?'],
    placeholder: 'Ask anything',
    recent: 'Pick up where you left off',
  },

  box: {
    leaves: (name: string) => `What goes to ${name}?`,
    sent: 'Your message, attachments, online chat history, instructions and tool results may go to this service.',
    projectSent: (across: boolean) => across
      ? 'This includes project files, and what it looks up in other project chats when you ask. Chats with local answers stay here.'
      : 'Project files can go too. Looking in other chats is off.',
    factsSent: (on: boolean) => on ? 'Saved memory can be included.' : 'Saved memory is not added. Earlier messages may still quote it.',
    cloudStart: 'The online model starts here. It can see your new message, new attachments and project files. Earlier messages stay on this device.',
    placeholder: 'Reply',
    label: 'Your message',
    send: 'Send',
    stop: 'Stop',
    remove: (name: string) => `Remove ${name}`,
    reading: 'Reading the file',
    effort: 'Reasoning effort',
    model: 'Choose a model',
    noModel: 'Choose a model',
    drop: 'Drop files to add them',
    readOnly: { name: 'Read-only', about: 'after a review. Ask for a change, or allow it here.', allow: 'Allow changes' },
  },

  efforts: {
    off: ['Off', 'Answers straight away'],
    on: ['On', 'Thinks before it answers'],
    low: ['Low', 'A quick think first'],
    medium: ['Medium', 'Good for most questions'],
    high: ['High', 'Slower, for hard problems'],
    xhigh: ['X-High', 'Thinks the longest'],
    max: ['Max', 'Highest model effort. Use /compare for multiple attempts locally.'],
  },
  /** Under a level that can't be chosen. */
  noEffort: { model: 'This model doesn’t have it', cloud: 'Only for models on this PC' },

  place: { local: 'Local', cloud: 'Cloud' },

  models: {
    find: 'Find a model',
    local: 'Local, on this PC',
    cloud: 'Cloud',
    favourites: 'Favourites',
    favourite: (name: string) => `Add ${name} to favourites`,
    unfavourite: (name: string) => `Remove ${name} from favourites`,
    none: 'No model has that name.',
    empty: 'No models yet',
    setup: 'Set up your first model',
    emptyAbout: 'Get started with Ollama, use LM Studio with a GPU or connect an online service with a key.',
    openSettings: 'Open settings',
    looking: 'Looking for your models',
    rename: (name: string) => `Rename ${name}`,
    renameTitle: 'Rename model',
    shownAs: 'Display name',
    restore: 'Leave blank to restore the original name.',
  },

  chat: {
    phases: {
      waiting: 'Waiting for its turn',
      opening: 'Opening the model app',
      loading: 'Loading the model',
      preparing: 'Preparing context',
    },
    /** What it reads. */
    reads: reading,
    behind: (title: string) => `Waiting for “${title}” to finish`,
    thinking: 'Thinking',
    answering: 'Answering',
    /** What it makes in the answer itself, by its kind. */
    making: {
      web: (name: string | null) => (name ? `Building “${name}”` : 'Building a page'),
      code: (name: string | null) => (name ? `Coding ${name}` : 'Coding'),
      document: (name: string | null) => (name ? `Writing “${name}”` : 'Writing a document'),
      diagram: (name: string | null) => (name ? `Drawing “${name}”` : 'Drawing'),
      change: (name: string | null) => (name ? `Changing “${name}”` : 'Making changes'),
    },
    worked: (ms: number) => `Worked for ${seconds(ms)}`,
    finished: 'Finished',
    earlierModel: (by: string) => by ? `Earlier work: ${by}` : 'Earlier work',
    earlierActions: 'Earlier answer actions',
    earlierActionsKeys: 'Right-click or press Shift+F10 for earlier answer actions.',
    earlierActionsTouch: 'Press and hold for earlier answer actions.',
    thoughts: 'Its thoughts',
    showSteps: 'Show steps',
    hideSteps: 'Hide steps',
    stopped: 'Stopped',
    interrupted: 'Interrupted when Prometheus closed',
    failed: 'Something went wrong',
    again: 'Try again',
    copyAnswer: 'Copy answer',
    copyQuestion: 'Copy question',
    edit: 'Edit question',
    editSend: 'Send',
    leftOut: (n: number) => `This chat is longer than the model’s memory, so ${n === 1 ? 'the oldest message was' : `the ${n} oldest messages were`} left out of this answer.`,
    latest: 'Go to the latest message',
    more: 'Show everything',
    less: 'Show less',
  },

  usage: {
    latest: 'Latest saved measurement',
    speed: (n: string) => `${n} tokens/s`,
    perSecond: 'tokens per second',
    amount: (n: number, guessed: boolean) => `${guessed ? '≈' : ''}${n.toLocaleString('en')}`,
    of: (part: string, whole: number, percent: number) => `${part} / ${whole.toLocaleString('en')} (${percent}%)`,
    context: 'Context used',
    contextSummary: (used: string, limit: number, percent: number) => `Context used: ${used} of ${limit.toLocaleString('en')} (${percent}%)`,
    nearlyFull: 'Nearly full. Answers may get worse. A new chat helps.',
    room: 'There is room for a longer conversation.',
    used: 'Tokens used',
    usedAbout: (given: string, written: string) => `Grey is input sent to the model: ${given}. Blue is what the model wrote: ${written}.`,
    worked: 'Worked for',
    thought: 'Thought for',
    seconds: (ms: number) => `${(ms / 1000).toFixed(1)} s`,
    estimated: '≈ means estimated, because the model app did not say.',
    timing: {
      title: 'Answer timing',
      prepare: 'Context & tool setup',
      provider: 'Model app setup',
      first: 'Request to first output',
      prefill: 'Prompt processing',
      generating: 'Model generation',
      loading: 'Model loading (reported)',
      evaluated: 'Prompt tokens processed',
      cached: 'Prompt tokens cached',
      duration: (ms: number) => ms < 1000 ? `${ms} ms` : `${(ms / 1000).toFixed(1)} s`,
      rounds: (n: number) => `${n} recorded answer round${n === 1 ? '' : 's'}. Provider measurements appear only when reported.`,
      overlap: 'Time to first output can include loading, reading and thinking. Times overlap.',
    },
    unknownPrice: 'Price unknown',
    answerCost: 'This answer',
    chatCost: 'Chat · visible cloud answers',
    credits: (n: string) => `${n} credits`,
  },

  settings: {
    title: 'Settings',
    look: 'Look',
    lookAbout: 'How Prometheus appears on your screen.',
    instructions: 'Instructions for every chat',
    instructionsAbout: 'Tell Prometheus how to answer. In a project, the model reads these first, then the project’s instructions.',
    instructionsHint: 'For example, keep answers short and explain unfamiliar words.',
    instructionsOnline: 'When you use an online model, Prometheus sends it these instructions too.',
    instructionsLength: (n: number) => count(n, 'character'),
    instructionsSpeed: 'Long instructions can slow down local models.',
    instructionsTooLong: 'Unsaved edits stay here until you close the app. Only saved instructions go to models.',
    theme: 'Theme',
    themeAbout: 'Light, dark, or whatever Windows uses.',
    themes: { light: 'Light', dark: 'Dark', windows: 'Same as Windows' },
    size: 'Text size',
    sizeAbout: 'Changes chats and menus.',
    sizes: { small: 'Small', medium: 'Medium', large: 'Large' },
    animate: 'Animate Nano',
    animateAbout: 'Turn off to keep it still.',
    showWork: 'Show work while answering',
    showWorkAbout: 'Show the current step while the model works. Click its status to see the full activity.',
    showVersions: 'Show version history',
    showVersionsAbout: 'The arrows and numbers of older versions of what was made. Hiding them deletes nothing.',
    asking: 'When Prometheus asks',
    askingAbout: 'Models can create, delete and write to chats for you. Online models, programs, GitHub and whole projects keep their own questions.',
    askFirst: 'Ask before changing chats',
    askFirstNames: { never: 'Never', create_and_delete: 'Creating and deleting', always: 'Always' },
    askFirstAbout: {
      never: 'It creates, deletes and writes to chats right away. A deleted chat is gone for good, except from your backups. It only asks when work keeps being shared out for long without a word from you.',
      create_and_delete: 'It asks before it creates, archives or deletes a chat. It writes to chats that are already there right away.',
      always: 'It asks before it creates, archives, deletes or writes to a chat.',
    },
    models: 'Models',
    modelsAbout: 'Prometheus finds the model apps on this PC by itself.',
    simple: 'Simple setup on your PC',
    simpleHow: 'Install Ollama on your PC. Open it, pick a small local model and send it a message to download it. Leave Ollama running.',
    localOnly: 'Ollama cloud models are hidden so local chats stay on this PC.',
    ollama: 'Get Ollama',
    fast: 'Fast local answers with a GPU',
    fastHow: 'Install LM Studio on your PC. Download a small chat model, load it and start the local server in Developer. Keep the default port.',
    studio: 'Get LM Studio',
    online: 'Use an online service',
    onlineHow: 'Choose a service, follow its key link, paste the key here and select a model. Requests leave your PC and may cost money.',
    first: 'Get your first answer',
    firstHow: 'For a local app, press Look again. Then open New chat, check the model below the box and send “What can you help me with?”',
    noApps: 'No model app found',
    noAppsAbout: 'It looks for Strata, Ollama, LM Studio and llama.cpp. Install or open one, then look again.',
    lookAgain: 'Look again',
    running: (n: number) => `Running, ${count(n, 'model')}`,
    loaded: (name: string) => `Running, ${name} is loaded`,
    closed: 'Installed, not running',
    locked: 'Running, but it asks for a key',
    connected: (n: number) => `Connected, ${count(n, 'model')} in your list`,
    start: 'Start',
    starting: 'Starting',
    stop: 'Stop',
    stopAbout: 'Unloads the model to free your graphics card',
    enterKey: 'Enter key',
    choose: 'Choose models',
    other: 'Another online service',
    otherAbout: 'OpenRouter, OpenAI, Grok and others, with your own key.',
    add: 'Add',
    localMemory: 'Memory size of local models',
    localMemoryAbout: (pages: number) => `Room for about ${pages} pages in Ollama and LM Studio. A larger size remembers more, but can be slower and needs more memory on your graphics card.`,
    strataMemory: 'Memory size in Strata',
    strataMemoryAbout: 'To change it, open Models in Strata and choose another “Conversation context”.',
    strataHolds: (name: string, pages: number, tokens: number) => `${name} holds about ${pages} pages (${tokens.toLocaleString('en')} tokens).`,
    localMemorySizes: { normal: 'Normal', large: 'Large', largest: 'Largest' },
    model: 'Model for new chats',
    modelAbout: 'You can change it in any chat.',
    effort: 'Reasoning effort for new chats',
    effortAbout: 'Higher takes longer and suits harder problems. A model without this level uses the closest one it has.',
    data: 'Your data',
    dataAbout: 'Your workspace stays on this PC. You can keep a second backup elsewhere.',
    copies: 'Local copies',
    copiesAbout: (latest: string | null, checked: string | null) => [
      latest ? `Newest file dated ${latest}.` : 'No backup files found.',
      checked ? `Daily copy checked for ${checked}.` : 'No daily copy confirmed this session.',
      'Prometheus keeps up to seven daily and two pre-update copies, plus manual backups.',
    ].join(' '),
    openFolder: 'Open folder',
    export: 'Take everything with you',
    exportAbout: 'Includes chats, memory, projects, your skills, saved file versions and app data. For PDFs, Office documents and ZIP files, only extracted content is saved. Linked folders are excluded.',
    exportDo: 'Export',
    bring: 'Import from Prometheus',
    bringAbout: 'Choose a trusted export ZIP. Prometheus checks a backup first and cancels on conflicts. Chats, projects and memories can inform future answers. Skills start off. Reconnect folders yourself. Only extracted text comes back for Office, PDF and ZIP files.',
    chooseZip: 'Choose ZIP',
    importing: 'Checking and importing…',
    imported: 'Imported. The backup is in Your data.',
    repeated: 'Already imported. Nothing changed.',
    exported: (n: number) => `Saved ${count(n, 'chat')}.`,
    about: 'About',
    version: (v: string) => `Prometheus ${v}`,
  },

  connect: {
    title: 'Connect an online service',
    another: 'Another',
    name: 'Name',
    url: 'Address',
    urlHint: 'It usually ends with /v1',
    key: 'Key',
    keyHint: 'Kept in the Windows password store on this PC.',
    getKey: (name: string) => `Get a key from ${name}`,
    connect: 'Connect',
    connecting: 'Checking the key',
    warning: 'What you write to a cloud model leaves this PC.',
    appTitle: (name: string) => `Key for ${name}`,
    appAbout: (name: string) => `${name} was set up to ask for a key. You can find it in its own settings.`,
  },

  pick: {
    title: (name: string) => `Models from ${name}`,
    about: 'Only the ones you choose appear in your model list.',
    find: 'Find a model',
    more: '200 shown. Search for more.',
    pictures: (model: string) => `Pictures for ${model}`,
    auto: 'Pictures · Automatic',
    yes: 'Allow pictures',
    no: 'Text only',
    freeOnly: 'Free only',
    free: 'Free',
    none: 'No model matches.',
    done: 'Done',
    key: 'Change key',
    disconnect: 'Disconnect',
    disconnectAsk: (name: string) => `Disconnect ${name}?`,
    disconnectAbout: 'Its key is removed from this PC. Your chats stay.',
  },
}

export type Text = typeof en
