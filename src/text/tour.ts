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

  goBack: ['Go back to a backup', 'Under Manage backups, choose a day and press “Use this backup”. What you have now is saved first, so you can return to it.'],
  levels: ['Thinking levels that fit the model', 'X-High is new, for models that can think even longer. The menu below a chat offers the levels a model really has and shows the others in grey.'],
  calmer: ['A calmer chat', 'Files show up when you ask for them or an answer changes them. The rest is one click away. With this switch you can hide old versions too.'],
  instructions: ['Your own instructions for every chat', 'Write here how Prometheus should answer you. It counts in every chat from your next question on.'],
  localMemory: ['How much local models remember', 'Settings shows how much of a chat your Strata models hold. For Ollama and LM Studio you can choose it. Larger can be slower and needs more graphics memory.'],
  search: ['Search your whole workspace', 'Find chats, messages, projects, documents, shared notes and Creations in one place. Filter by type, project or date and open a match directly.'],
} as const
