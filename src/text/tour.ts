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

  gameThreads: ['Threads in chats with a game', 'Every chat of a project can start threads, now also one with a game in it. Try “Use one thread for each hero”. Before, a model on your PC said that it can’t.'],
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
} as const
