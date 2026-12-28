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

  game: ['Make your own video game', 'Describe it in a chat. Prometheus begins with a game that already works, turns it into yours, and plays it before you do. Type /game and it asks what it needs to know.'],
  gameAsk: '/game A fox collects mushrooms in a forest',
  gamePoint: ['Point at it and say what should change', 'Press the pointer above the game and click something in it. The game waits meanwhile. “Slower”, “bigger” or “three of them” is enough.'],
  gameChange: 'Make this one slower',
  gameThing: 'bee',
  gameShare: ['Share it with friends', 'The share button puts the whole game into one file. It opens in any browser, on phones too. The buttons beside it pause the game, begin again and fill the screen.'],
  protect: ['Keep your next message', 'You can start typing while your previous message is sending. Your next draft stays in the box. Creations also opens faster in large libraries.'],
  sample: 'src/cart.js · lines 12–36 of 80',
  resume: ['Pick up an interrupted task', 'Choose Resume task in the chat to continue with the saved request and recent steps. On PC, paste a GitHub repository link in a new chat to open it.'],
} as const
