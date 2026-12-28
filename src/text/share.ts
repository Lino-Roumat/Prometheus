// The words of the window that gives a game to others: see src/games/Share.tsx.

export const share = {
  /** The button above a game. */
  open: 'Share your game',
  about: 'Whoever plays it doesn’t need Prometheus.',
  file: 'Send it to someone',
  fileAbout: 'The whole game becomes one file. Send it by mail, in a chat or on a USB stick. It opens in any browser on a computer.',
  offline: 'It needs no internet, because everything is inside.',
  save: 'Save the game',
  saved: 'Saved',
  size: (bytes: number) => (bytes < 1_000_000 ? `${Math.max(1, Math.round(bytes / 1000))} KB` : `${(bytes / 1_000_000).toFixed(1)} MB`),
  online: 'Put it online for free',
  onlineAbout: 'Then anyone can play it with a link, on phones too. itch.io is a site for small games and costs nothing.',
  steps: [
    'Save the game with the button above.',
    'Open itch.io, make an account, and choose “Upload new project”.',
    'As kind of project choose “HTML”.',
    'Upload the file, and tick “This file will be played in the browser”.',
    'Tick “Mobile friendly”, choose “Public”, and save.',
  ],
  site: 'Open itch.io',
  /** Without this a phone can't play it. */
  keys: 'So far this game only listens to a keyboard. On a phone nobody could play it.',
  /** The same on the phone, above the game. */
  keysHere: 'This game only listens to a keyboard.',
  keysAdd: 'Add touch buttons',
  keysAsked: (title: string) => `Add touch buttons to “${title}”.`,
  keysSaid: (swap: string) => `Done. On a phone the game has buttons for its keys now.\n\n\`\`\`html\n${swap}\n\`\`\``,
  /** For a model, when we can't read in the code which keys there are. */
  keysWords: 'Add buttons on the screen for every key this game uses. Put this at the end of the page, with the keys of this game: <script>touchKeys(\'ArrowLeft\', \'ArrowRight\', \'Space\')</script>. touchKeys is there already and makes the buttons.',
  sites: (all: string[]) => `It still needs the internet, for ${all.join(', ')}.`,
  files: (all: string[]) => `It asks for files that aren’t in it: ${all.join(', ')}.`,
}
