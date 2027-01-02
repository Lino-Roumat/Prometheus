// The shapes the core sends. They mirror the Rust ones in core/src.

import type { FileInfo } from './files/types'
import type { Brought, Held, Told, Wanted } from './links/types'
import type { Skill } from './skills/types'

export type { FileInfo, ZipFiles } from './files/types'
export type Place = 'local' | 'cloud'
export type Effort = 'off' | 'on' | 'low' | 'medium' | 'high' | 'xhigh' | 'max'

export interface Problem {
  code: string
  app?: string
  detail?: string
}

export interface Chat {
  id: string
  title: string
  named: boolean
  pinned: boolean
  model: string | null
  effort: Effort
  createdAt: number
  updatedAt: number
  projectId: string | null
  /** The model may search the web. */
  web: boolean
  /** The chat it was branched off from, while that exists. */
  branchOf: string | null
  /** The chat that began it with a job, while that exists. */
  parent: string | null
  /** The chat that waits for what it does now, or did last. Any conversation of a project can be asked by another one. */
  worksFor: string | null
  /** It gave out jobs itself and has not heard of all of them, so its last answer is not its last word. */
  waits: boolean
  /** Its last answer ended with a question to the chat that gave it its job. */
  asks: boolean
  /** How its last answer ended, or that it is being written. */
  last: Message['state'] | null
  /** The person put it away. */
  archived: boolean
  /** Where Prometheus put what is built in it, on the PC. */
  folder?: string | null
}

/** What the model could not read of the files. */
export interface FilesLeft {
  /** Files of the project of which it only read parts. */
  partial: number
  /** The same for files added to the questions. Answers from before 1.5.3 don't say. */
  attached?: number
  pictures: number
}

export interface Project {
  id: string
  name: string
  about: string
  instructions: string
  icon: string
  colour: string
  pinned: boolean
  /** The person put it away, with everything in it. */
  archived: boolean
  createdAt: number
  updatedAt: number
  files: FileInfo[]
  /** Where the coding agent works, on this PC. */
  folder: string | null
  /** What that folder is a copy of, on GitHub. */
  repo: Repo | null
}

export interface Repo {
  /** Its owner and its name, such as "lino/boat". */
  name: string
  main: string
  private: boolean
  archived: boolean
  /** The pull request the folder was last on. */
  pull: { number: number; title: string; branch: string } | null
}

export interface Memory {
  id: string
  kind: 'you' | 'answers' | 'project'
  projectId: string | null
  text: string
  /** The chat it was learned in, while that chat exists. */
  chatId: string | null
  byPerson: boolean
  learnedAt: number
}

/** What was remembered after an answer. */
export interface MemoryStep {
  act: 'saved' | 'forgot'
  canUndo: boolean
  undone: boolean
  facts: string[]
}

/** One use of a tool. */
export interface Step {
  id: string
  /** Steps with the same number were asked for at the same time. */
  round: number
  tool: string
  state: 'waiting' | 'running' | 'asking' | 'done' | 'failed' | 'refused' | 'stopped'
  /** Each tool has its own form, see src/steps/kinds.tsx. */
  shown: unknown
  /** How much of the answer and of the thinking was there before it. */
  bodyAt: number
  thinkingAt: number
  totalMs: number | null
}

/** What an answer changed in the project's folder. */
export interface Changes {
  state: 'running' | 'done' | 'undoing' | 'undone' | 'bringingBack'
  /** Prometheus closed before the answer ended. */
  cutShort: boolean
  changes: { kind: 'new' | 'changed' | 'deleted'; path: string }[]
  /** What undo does not cover, and why. */
  leftOut: Record<string, 'rebuilt' | 'unreadable'>
}

/** A step that waits for the person, and its chat. */
export interface Question {
  step: string
  chat: string
}

export interface Message {
  id: string
  chatId: string
  parentId: string | null
  role: 'user' | 'assistant'
  body: string
  thinking: string
  state: 'done' | 'waiting' | 'running' | 'stopped' | 'interrupted' | 'failed'
  problem: Problem | null
  model: string | null
  modelName: string | null
  place: Place | null
  thinkingMs: number | null
  /** End in UTF-16 units and elapsed milliseconds for each thought. */
  thoughtTimes?: [number, number][]
  totalMs: number | null
  /** What it took. null when it is not known, such as for an answer that was stopped. */
  usage: Usage | null
  leftOut: number
  filesLeft: FilesLeft | null
  /** How many remembered facts did not fit. */
  factsLeft: number
  memory: MemoryStep | null
  steps: Step[]
  changes: Changes | null
  createdAt: number
  files: FileInfo[]
  /** What an answer that was not finished should have taken the place of. That can still come back. */
  earlier: string | null
  /** It came along when this chat was branched off. */
  copied: boolean
  /** Who wrote a question when it was not the person: another chat gave a job, Prometheus brings results, or a model
   *  began this chat because the person asked for it in another one. */
  writtenBy: 'job' | 'results' | 'asked' | 'answers' | 'questions' | 'reply' | null
  /** The chat that gave this job, while that exists. */
  givenBy: string | null
  /** The threads whose results come with this question, or who asks and who replies. */
  brings: Brought[]
  /** The skill whose command begins this question. */
  skill: { name: string } | null
  /** The skills this answer had to do without. */
  without: string[]
  /** What another chat told this one, which went along with this question. */
  told: Told[]
}

export type Phase = 'waiting' | 'opening' | 'loading' | 'preparing' | 'reading'

export interface Progress {
  messageId: string
  phase: Phase | null
  /** The chat being answered first, while waiting. */
  behind: string | null
  /** The other chats whose words are new to the model, while it reads. */
  from: string[]
  /** The tool the model writes a call for, with what its step will show at first, as far as that is known. */
  calling: Pick<Step, 'tool' | 'shown'> | null
  /** The page of a build that it writes into a file now, as far as it is there. */
  page?: { path: string; text: string } | null
}

export interface OpenChat {
  chat: Chat
  messages: Message[]
  running: Progress | null
  /** What it holds of creations besides its own words, oldest first. */
  versions: Held[]
  /** After a review nothing may be changed, until the person asks for it. */
  readOnly?: boolean
}

export interface Model {
  key: string
  id: string
  name: string
  source: string
  sourceName: string
  place: Place
  vision: boolean
  visionOverride?: boolean | null
  tools: boolean
  efforts: Effort[]
  memory: number | null
  loaded: boolean
  free: boolean
}

export interface Source {
  id: string
  kind: string
  name: string
  place: Place
  status: 'ready' | 'closed' | 'locked' | 'trouble'
  problem: Problem | null
  models: Model[]
  added: boolean
}

export interface Preset {
  kind: string
  name: string
  url: string
  keys: string
}

export type SearchHit = Found & { query: string }

export interface Found {
  messageId: string | null
  chatId: string
  title: string
  excerpt: string
  updatedAt?: number
}

export type AskFirst = 'never' | 'create_and_delete' | 'always'

export interface Settings {
  instructions?: string
  aliases?: Record<string, string>
  expandWork?: boolean
  /** The arrows that lead to older versions. On unless turned off. */
  showVersions?: boolean
  theme?: 'light' | 'dark' | 'windows'
  size?: 'small' | 'medium' | 'large'
  animate?: boolean
  model?: string
  effort?: Effort
  localMemory?: 'normal' | 'large' | 'largest'
  memory?: boolean // Remember things. On unless turned off.
  /** Cloud models may read it. Off unless turned on. */
  memoryCloud?: boolean
  /** Before an answer in a project, look in its other chats. On unless turned off. */
  lookAcross?: boolean
  /** Before a model creates, deletes or writes to chats. See core/src/threads/asks.rs. */
  askFirst?: AskFirst
  /** Web search in new chats. On unless turned off. */
  web?: boolean
  wikiFallback?: boolean
  /** New versions come by themselves. They do unless turned off. */
  updates?: boolean
  /** The newest version whose tour was shown. */
  toured?: string
  /** Where the person was when Prometheus closed for an update, and the version before it. */
  back?: { request?: string; attachments?: boolean; from?: string; chat: string | null; beside?: string[]; words: Record<string, string> } | null
  /** The sidebar on the right is open. */
  aside?: boolean
}

/** What is known about a newer Prometheus, and how the last update went. See core/src/update/mod.rs. */
export type Update = { went: { version: string; well: boolean } | null } & (
  | { state: 'idle' | 'looking' | 'current' }
  | { state: 'fetching'; version: string; percent: number }
  | { state: 'ready' | 'leaving'; version: string; request?: string }
  | { state: 'trouble'; problem: Problem }
)

/** A page an answer may lean on. The model writes its number, like [2]. */
export interface WebSource {
  n: number
  title: string
  url: string
  date?: string
}

/** A search, or a page that was read. */
export interface Looked {
  what: string
  sources: WebSource[]
  problem?: Problem
}

/** The free search service, and what is left of its allowance. */
export interface WebStatus {
  service: string
  searches: number
  daily: number
  againAt: number
}

/** An answer whose pages should be opened, to see whether they work. */
export type TryOut = { ask: string; chatId: string; messageId: string; body: string }
export type TryPage = { ask: string; html: string; script: string | null; beside: boolean; kept: Record<string, string> | null }
/** An answer whose games Prometheus wants to play: those in its words, and the project's files it changed. */
export type Made = { ask: string; chatId: string; messageId: string; body: string; files: string[]; history: string[] | null }

/** What became of the apps the person opened with Play, by the step that offered them. The trouble is what one
 *  wrote last when it ended and was not meant to. */
export type Apps = Record<string, { now: 'starting' | 'open' | 'closed'; trouble: string | null }>

export interface Start {
  chats: Chat[]
  projects: Project[]
  skills: Skill[]
  busy: string[]
  waiting: string[]
  asking: Question[]
  settings: Settings
  favourites: string[]
  presets: Preset[]
  notice: Problem | null
  version: string
  apps: Apps
  update: Update
}

export interface Words {
  type: 'words'
  chatId: string
  messageId: string
  bodyAt: number
  body: string
  thinkingAt: number
  thinking: string
  thinkingMs: number | null
}

export interface Usage {
  timing?: import("./chat/usageTiming").UsageTiming | null
  creditNanos?: number | null
  input: number
  output: number
  context: number
  limit: number | null
  /** Tokens written each second. */
  speed: number | null
  /** The model app did not say how much it read, so Prometheus estimated it. The same for what it wrote. */
  inputGuessed: boolean
  outputGuessed: boolean
}

export type CoreEvent =
  | Words
  | { type: 'thoughts'; chatId: string; messageId: string; times: [number, number][] }
  | ({ type: 'phase'; chatId: string } & Omit<Progress, 'calling' | 'page'>)
  | { type: 'page'; chatId: string; messageId: string; path: string; at: number; text: string }
  | ({ type: 'calling'; chatId: string; messageId: string } & NonNullable<Progress['calling']>)
  | { type: 'step'; chatId: string; messageId: string; step: Step }
  | { type: 'begun'; chatId: string }
  | { type: 'finished'; chatId: string; messageId: string }
  | { type: 'chat'; chat: Chat }
  | { type: 'models' }
  | { type: 'memory'; chatId: string; messageId: string }
  | { type: 'project'; project: Project }
  | { type: 'download'; projectId: string; percent: number }
  | { type: 'app'; step: string; now: Apps[string]['now']; trouble: string | null }
  | { type: 'elsewhere' }
  | ({ type: 'creations' } & Wanted)
  | { type: 'versions'; chats: string[] }
  | ({ type: 'tryout' } & TryOut)
  | ({ type: 'trypage' } & TryPage)
  | ({ type: 'made' } & Made)
  | { type: 'phones' }
  | { type: 'update'; update: Update }
  | { type: 'problem'; problem: Problem }
  // these three are said on the phone itself, by src/phone/door.ts
  | { type: 'away' }
  | { type: 'back' }
  | { type: 'removed' }
