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

  buttons: ['Card games are checked too', 'Prometheus now also plays games made of buttons, and has the model repair what doesn’t start. A change that a model wrote incompletely is no longer lost.'],
  /** The game in the picture, and what it said. */
  cards: 'Card battle',
  cardsError: 'log is not defined',

  cloud: ['Connect Claude or Gemini', 'Add a service with your own key. Choose models and check the pictures setting for each one. The service receives pictures you send to a model that can see them.'],
  spending: ['Check a cloud answer', 'Open the usage card below an answer for its price and the total for visible cloud answers. Missing charges show as unknown.'],
  scan: ['Ask about a scan', 'Choose PDF page under + and enter a page number. Check where the picture will go and choose a model that can see it.'],
  documents: ['Take a document with you', 'Open a finished document in Crafts. Use the arrow beside Save for editable Word text or PDF page images. Save keeps Markdown.'],
  moreSearch: ['When free searches run out', 'You can let English Wikipedia receive search words when You.com runs out. This is off until you turn it on.'],
} as const
