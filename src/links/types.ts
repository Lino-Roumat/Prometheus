// Creations and conversations that came from another chat, as the core gives them.

/** Where a file came from, when it was not from the person's PC: something a model made, or a conversation. */
export interface Link {
  creation?: string
  chat?: string
  kind: string
  language: string
  /** A model on this PC wrote some of it. */
  local: boolean
}

/** A version of a creation that no answer holds: linked or opened in a chat, or changed in another one. */
export interface Held {
  file: string
  creation: string
  name: string
  kind: 'web' | 'diagram' | 'code' | 'document'
  language: string
  content: string
  at: number
  /** The message of this chat that brought it. Null when it was changed in another one. */
  message: string | null
  chat: string | null
  /** The other chat it was made in, while that exists. */
  home: string | null
  changed: boolean
  /** The answer it was first made in is not there any more. */
  gone: boolean
}

/** What a model wants to know of the creations: all, or those of one project, and what one of them says. */
export interface Wanted {
  ask: string
  projectId: string | null
  whole: string | null
}

/** A conversation whose words went to the model with a question, and those words. */
export interface Elsewhere {
  chatId: string
  messageId: string
  title: string
  /** The main chat, which has the name of the project. */
  main: boolean
  /** The person said it, and not a model. */
  byPerson: boolean
  excerpt: string
}

/** What a chat told another one of its project, such as a decision that changed. */
export interface Told {
  chatId: string
  messageId: string
  title: string
  main: boolean
  words: string
  createdAt: number
}

/** A thread that comes back with a question to the chat that gave it a job. No answer when it did not finish. */
export interface Brought {
  thread: string
  name: string
  answer: string | null
}
