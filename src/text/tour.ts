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

  watch: ['Watch it being built', 'See the code of a page appear while it is written. Press Preview to see what is there so far. When it is done, Prometheus shows the finished page by itself.'],
  /** The code in the picture. */
  boatPage: `<!doctype html>
<title>The little boat</title>
<style>
  body { background: #eef6f8; }
  .boat { width: 40%; }
</style>
<h1>The little boat</h1>
<p>It leaves at noon.</p>`,
  office: ['Word, Excel and PowerPoint', 'Add these files here, or drop them into a chat, and ask about them. Prometheus reads text and tables, but not pictures or old formats like .doc.'],
  equal: ['Projects without a main chat', 'All conversations of a project are equal now, and each can work with the others. Your old main chat is still there, as a conversation called “Main chat”.'],
  crafts: ['Creations are now Crafts', 'Here is all that Prometheus made: apps, pages, diagrams and documents, and now code files too. What it saved into a project is here as well.'],
  asking: ['Choose when Prometheus asks', 'Should it ask before it creates, deletes or writes to chats? Choose here. At first it asks for creating and deleting, and writes to chats without a question.'],
  doing: ['See what Prometheus is doing', 'The step it works on now has a turning ring. And “Reading” says what it reads: your message, a file or another conversation.'],
  /** The steps in the picture. */
  boat: ['Read the plan', 'Draw the boat', 'Try it in the water'],
  boatFile: 'plan.pdf',
} as const
