// What the core says about skills: see core/src/skills and core/src/store/skills.rs.

/** What has to be there before one can do its work. */
export type Needs = 'nothing' | 'folder' | 'programs'

export type Origin =
  | { is: 'ready' }
  | { is: 'own' }
  | { is: 'file'; name: string }
  | { is: 'github'; repo: string; path: string; version: string; branch: string }

/** A skill on this PC. */
export interface Skill {
  id: string
  /** Its command, without the "/". */
  name: string
  about: string
  when: string
  /** Empty for the person's own. */
  maker: string
  icon: string
  origin: Origin
  needs: Needs
  on: boolean
  /** It may start by itself. */
  alone: boolean
  /** A model on this PC wrote it, and no online service gets it. */
  stays: boolean
  createdAt: number
  usedAt: number
  tokens: number
  /** Of the short form for models on this PC, when there is one. */
  shortTokens: number | null
  files: string[]
}

/** What to know before using one. */
export type Note = 'unix' | 'python' | 'node' | 'hooks' | 'opening' | 'connector'
/** What people who mean harm put into skills. */
export interface Alarm {
  what: 'fetches_program' | 'hidden_program' | 'passwords' | 'guards_off' | 'keeps_secret' | 'sends_away' | 'unseen_letters' | 'sealed'
  /** Empty for the text of the skill itself. */
  file: string
  line: string
}

export interface SkillFile {
  name: string
  size: number
  program: boolean
  /** null when it holds no words. */
  text: string | null
}

/** Everything a skill holds. */
export interface Inside {
  words: string
  short?: string | null
  files: SkillFile[]
}

export interface Whole extends Inside {
  skill: Skill
  notes: Note[]
  alarms: Alarm[]
  /** All of it as one file, for one that has no others. */
  file: string
}

/** One of those to choose from. */
export interface Found {
  name: string
  about: string
  when: string
  maker: string
  icon?: string
  needs: Needs
  notes: Note[]
  alarms: Alarm[]
  alone: boolean
  files: number
  tokens: number
  /** The person's copy of it. */
  have: string | null
  /** One of theirs has this name. */
  taken: boolean
  /** The others here that it sends the model to. */
  leads: string[]
  /** It is only here because another one needs it. */
  also: boolean
}

export interface Shelf {
  look: string
  from: Origin | null
  skills: Found[]
}

/** What is different where a skill came from. */
export interface Newer {
  look: string
  n: number
  change: { diff: string; added: number; removed: number }
  files?: string[]
  alarms?: Alarm[]
}

/** A new skill that a model wrote, for the person to look over. */
export interface Card {
  name: string
  when: string
  words: string
  stays: boolean
  /** The person's own skill that gets these words. */
  replaces?: string
  end?: 'saved' | 'dropped'
}
