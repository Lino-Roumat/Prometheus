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

  equal: ['Projects without a main chat', 'All conversations of a project are equal now, and each can work with the others. Your old main chat is still there, as a conversation called “Main chat”.'],
  crafts: ['Creations are now Crafts', 'Here is all that Prometheus made: apps, pages, diagrams and documents, and now code files too. What it saved into a project is here as well.'],
  asking: ['Choose when Prometheus asks', 'Should it ask before it creates, deletes or writes to chats? Choose here. At first it asks for creating and deleting, and writes to chats without a question.'],
  doing: ['See what Prometheus is doing', 'The step it works on now has a turning ring. And “Reading” says what it reads: your message, a file or another conversation.'],
  /** The steps in the picture. */
  boat: ['Read the plan', 'Draw the boat', 'Try it in the water'],
  boatFile: 'plan.pdf',
  goBack: ['Go back to a backup', 'Under Manage backups, choose a day and press “Use this backup”. What you have now is saved first, so you can return to it.'],
  levels: ['Thinking levels that fit the model', 'X-High is new, for models that can think even longer. The menu below a chat offers the levels a model really has and shows the others in grey.'],
  calmer: ['A calmer chat', 'Files show up when you ask for them or an answer changes them. The rest is one click away. With this switch you can hide old versions too.'],
  instructions: ['Your own instructions for every chat', 'Write here how Prometheus should answer you. It counts in every chat from your next question on.'],
} as const
