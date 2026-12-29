// The tours that show what is new. How to write one: ARCHITECTURE.md, "The tour of a version".

export const tour = {
  title: 'What’s new',
  about: 'A short tour of the newest versions.',
  take: 'Take the tour',
  from: (version: string) => `New in version ${version}`,
  at: (n: number, of: number) => `${n} of ${of}`,
  skip: 'Skip',
  back: 'Back',
  next: 'Next',
  done: 'Done',
  notes: 'Read more',

  localMemory: ['How much local models remember', 'Settings shows how much of a chat your Strata models hold. For Ollama and LM Studio you can choose it. Larger can be slower and needs more graphics memory.'],
  search: ['Search your whole workspace', 'Find chats, messages, projects, documents, shared notes and Creations in one place. Filter by type, project or date and open a match directly.'],
  large: ['Working with more chats', 'Branching a long chat is faster. If a chat changes while Creations is loading, the list refreshes so you can still find everything you made.'],
} as const
