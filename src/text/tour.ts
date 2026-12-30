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
  firstAnswer: ['Your first answer', 'No model yet? Follow the setup link in the message box. With a cloud model, open the question above your message to see what the service can receive.'],
  decisions: ['Decisions across chats', 'Ask about character colours in another chat of your project. Name the game to narrow the results. Only the current conversation versions count.'],
} as const
